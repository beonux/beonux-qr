// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Codes with a hole that belongs to them: its modules are light because the
//! code says so, not because somebody took them away.
//!
//! A code that is larger than its text is filled up with bits that a scanner
//! skips. Each of them turns a fixed set of modules, its own and those of the
//! error correction, so the bits that make a given module light are found by
//! solving linear equations. The error correction stays whole.

use super::{bits, ecc, mask, place, EcLevel, QrCode, QrError};

/// What a module should be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wish {
    /// Light, or there is no such code.
    Light,
    /// Dark, if that is still possible.
    Dark,
    /// As it comes.
    Any,
}

fn bit(words: &[u8], at: usize) -> bool {
    words[at / 8] >> (7 - at % 8) & 1 == 1
}

fn add(words: &mut [u8], other: &[u8]) {
    for (a, b) in words.iter_mut().zip(other) {
        *a ^= b;
    }
}

/// For each bit that a scanner skips, all bits of the code that it turns.
fn levers(used: usize, version: u8, level: EcLevel) -> Vec<Vec<u8>> {
    let words = ecc::data_words(version, level);
    let lever = |at: usize| {
        let mut data = vec![0; words];
        data[at / 8] = 0x80 >> (at % 8);
        ecc::protect(&data, version, level)
    };
    (used * 8..words * 8).map(lever).collect()
}

/// A code on the way to its hole.
#[derive(Clone)]
struct Draft {
    words: Vec<u8>,
    /// What can still be turned without touching what is settled.
    levers: Vec<Vec<u8>>,
}

impl Draft {
    /// Takes the lever for the bit `at` out, so that no other turns it.
    fn take(&mut self, at: usize) -> Option<Vec<u8>> {
        let found = self.levers.iter().position(|lever| bit(lever, at))?;
        let lever = self.levers.swap_remove(found);
        for other in self.levers.iter_mut().filter(|other| bit(other, at)) {
            add(other, &lever);
        }
        Some(lever)
    }

    /// Makes the bit `at` be `dark`, and says whether it is.
    fn settle(&mut self, at: usize, dark: bool) -> bool {
        let lever = self.take(at);
        if let Some(lever) = lever.filter(|_| bit(&self.words, at) != dark) {
            add(&mut self.words, &lever);
        }
        bit(&self.words, at) == dark
    }
}

/// The wishes for one code: each with its bit, and the module of that bit.
struct Task {
    version: u8,
    level: EcLevel,
    width: usize,
    light: Vec<(usize, usize)>,
    dark: Vec<(usize, usize)>,
}

impl Task {
    fn new(plain: &[u8], version: u8, level: EcLevel, wish: impl Fn(usize, usize) -> Wish) -> Self {
        let width = place::width(version);
        let fixed = place::Grid::new(version, plain).fixed;
        let places = place::path(width).filter(|i| !fixed[*i]);
        let places: Vec<(usize, usize)> = places.take(plain.len() * 8).enumerate().collect();
        let wanted = |what: Wish| {
            let here = |(_, i): &&(usize, usize)| wish(i % width, i / width) == what;
            places.iter().filter(here).copied().collect()
        };
        Task {
            version,
            level,
            width,
            light: wanted(Wish::Light),
            dark: wanted(Wish::Dark),
        }
    }

    /// The modules with this mask on, or `None` when one of the hole is dark.
    fn solve(&self, mut draft: Draft, pattern: u32) -> Option<Vec<bool>> {
        let turned = |i: usize| mask::turns(pattern, i % self.width, i / self.width);
        let mut light = self.light.iter();
        if !light.all(|&(at, i)| draft.settle(at, turned(i))) {
            return None;
        }
        for &(at, i) in &self.dark {
            draft.settle(at, !turned(i));
        }
        let grid = place::Grid::new(self.version, &draft.words);
        Some(mask::masked(&grid, self.level, pattern))
    }
}

/// The code of `data` in `version` with the modules that `wish` asks for, by
/// column and row; `None` when a module of the hole cannot be light.
pub(crate) fn encode(
    data: &[u8],
    version: u8,
    level: EcLevel,
    wish: impl Fn(usize, usize) -> Wish,
) -> Result<Option<QrCode>, QrError> {
    let (plain, used) = bits::encode_in(&bits::Text::new(data), version, level)?;
    let draft = Draft {
        words: ecc::protect(&plain, version, level),
        levers: levers(used, version, level),
    };
    let task = Task::new(&draft.words, version, level, &wish);
    let solved = (0..8).filter_map(|pattern| task.solve(draft.clone(), pattern));
    // The mask also decides about modules that no lever turns.
    let width = task.width;
    let asked = |i: &usize| wish(i % width, i / width) == Wish::Dark;
    let granted = |dark: &Vec<bool>| (0..dark.len()).filter(asked).filter(|i| dark[*i]).count();
    let best = solved.max_by_key(granted);
    Ok(best.map(|dark| QrCode::from_grid(dark, version, level)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::read::read;
    use crate::Color;

    fn hole(x: usize, y: usize) -> Wish {
        let inside = |p: usize| (9..28).contains(&p);
        if inside(x) && inside(y) {
            Wish::Light
        } else {
            Wish::Any
        }
    }

    #[test]
    fn a_code_with_a_hole_still_has_its_text_and_every_check() {
        for text in ["https://beonux.com", "7", "Größe"] {
            let code = encode(text.as_bytes(), 5, EcLevel::L, hole);
            let code = code.unwrap().unwrap();
            for i in 0..37 * 37 {
                let at = (i % 37, i / 37);
                assert!(hole(at.0, at.1) == Wish::Any || code[at] == Color::Light);
            }
            // `read` checks each block of the error correction.
            assert_eq!(read(&code).0, text.as_bytes());
        }
    }

    #[test]
    fn a_hole_that_is_too_large_for_the_text_is_refused() {
        let long = [b'a'; 90];
        assert_eq!(encode(&long, 5, EcLevel::L, hole), Ok(None));
        for length in [107, 8000] {
            let error = encode(&vec![b'a'; length], 5, EcLevel::L, hole);
            assert_eq!(error, Err(QrError::DataTooLong));
        }
    }
}
