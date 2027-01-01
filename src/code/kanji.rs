// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Japanese letters in 13 bits instead of 24 (ISO/IEC 18004, 7.4.6).
//!
//! The table has the rows of JIS X 0208, 94 letters each. A dot stands where
//! there is no letter, where two common tables disagree about it, so that
//! readers could show another one, and where UTF-8 takes two bytes.

use std::collections::HashMap;
use std::sync::OnceLock;

const ROWS: &str = include_str!("tables/jis-x-0208.txt");

/// The number a letter is written as, from its row and its place in it, both
/// counted from 0. Shift JIS puts two rows behind each first byte.
fn number(row: usize, place: usize) -> u32 {
    let second = match row % 2 {
        0 => place + usize::from(place >= 63),
        _ => place + 0x5F,
    };
    (row / 2 * 0xC0 + second) as u32
}

fn table() -> &'static HashMap<char, u32> {
    static TABLE: OnceLock<HashMap<char, u32>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let rows = ROWS.lines().enumerate();
        let letters = rows.flat_map(|(row, letters)| {
            let places = letters.chars().enumerate();
            places.map(move |(place, letter)| (letter, number(row, place)))
        });
        letters.filter(|(letter, _)| *letter != '.').collect()
    })
}

/// Where a byte stands in a letter of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// In no such letter.
    Out,
    First,
    Middle,
    Last,
}

/// The place of each byte of `data`.
pub(super) fn places(data: &[u8]) -> Vec<Place> {
    let Ok(text) = core::str::from_utf8(data) else {
        return vec![Place::Out; data.len()];
    };
    let mut places = Vec::with_capacity(data.len());
    for letter in text.chars() {
        if table().contains_key(&letter) {
            places.extend([Place::First, Place::Middle, Place::Last]);
        } else {
            places.extend(vec![Place::Out; letter.len_utf8()]);
        }
    }
    places
}

/// The number for the three bytes of a letter of the table.
pub(super) fn value(bytes: &[u8]) -> u32 {
    let letter = core::str::from_utf8(bytes).unwrap_or("").chars().next();
    letter.and_then(|l| table().get(&l)).copied().unwrap_or(0)
}

/// The letter that is written as `wanted`.
#[cfg(any(test, fuzzing))]
pub(super) fn letter(wanted: u32) -> char {
    let found = table().iter().find(|(_, number)| **number == wanted);
    *found.expect("a letter of the table").0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_have_the_numbers_of_the_standard() {
        // The two examples of ISO/IEC 18004, 7.4.6.
        assert_eq!(value("点".as_bytes()), 0xD9F);
        assert_eq!(value("茗".as_bytes()), 0x1AAA);
    }

    #[test]
    fn every_row_has_94_places_and_every_letter_one_number() {
        assert!(ROWS.lines().all(|row| row.chars().count() == 94));
        let letters = ROWS.chars().filter(|l| !['.', '\n'].contains(l)).count();
        let mut numbers: Vec<u32> = table().values().copied().collect();
        numbers.sort_unstable();
        numbers.dedup();
        assert_eq!((numbers.len(), table().len()), (letters, letters));
        assert!(numbers.iter().all(|number| *number < 1 << 13));
    }

    #[test]
    fn a_letter_that_readers_disagree_about_is_left_out() {
        for text in ["\u{301C}", "\u{FF5E}", "a", "é", "\u{1F600}"] {
            assert!(places(text.as_bytes()).iter().all(|p| *p == Place::Out));
        }
        assert_eq!(places(&[0xE7, 0x82]), [Place::Out; 2], "not UTF-8");
    }
}
