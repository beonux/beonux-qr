// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A reader for clean codes, only for tests and fuzzing: whatever the
//! encoder makes must come back out of its modules.

use super::{ecc, kanji, mask, place, Color, EcLevel, QrCode};

const LEVELS: [EcLevel; 4] = [EcLevel::M, EcLevel::L, EcLevel::H, EcLevel::Q];

/// Bits read from the front.
struct Bits<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Bits<'_> {
    fn left(&self) -> usize {
        self.bytes.len() * 8 - self.at
    }

    fn take(&mut self, count: usize) -> usize {
        (0..count).fold(0, |value, _| {
            let bit = self.bytes[self.at / 8] >> (7 - self.at % 8) & 1;
            self.at += 1;
            value << 1 | usize::from(bit)
        })
    }
}

/// The level and the mask, from the bits around the first finder pattern;
/// the second copy must be the same.
fn format(code: &QrCode) -> (EcLevel, u32) {
    let read = |copy: usize| {
        (0..15).rev().fold(0, |bits, i| {
            let place = place::format_places(i, code.width())[copy];
            bits << 1 | u32::from(code[place] == Color::Dark)
        })
    };
    assert_eq!(read(0), read(1), "both copies of the format");
    let bits = (read(0) ^ 0x5412) >> 10;
    (LEVELS[bits as usize >> 3], bits & 7)
}

/// The codewords in the order they lie on the grid.
pub(super) fn words(code: &QrCode, mask: u32) -> Vec<u8> {
    let width = code.width();
    let fixed = place::Grid::new(code.version(), &[]).fixed;
    let bits: Vec<u8> = place::path(width)
        .filter(|i| !fixed[*i])
        .map(|i| {
            let (x, y) = (i % width, i / width);
            u8::from((code[(x, y)] == Color::Dark) != mask::turns(mask, x, y))
        })
        .collect();
    bits.chunks_exact(8)
        .map(|w| w.iter().fold(0, |b, bit| b << 1 | bit))
        .collect()
}

fn length_bits(mode: usize, version: u8) -> usize {
    let range = usize::from(version > 9) + usize::from(version > 26);
    match mode {
        1 => [10, 12, 14][range],
        2 => [9, 11, 13][range],
        8 => [8, 10, 12][range],
        _ => [8, 16, 16][range],
    }
}

fn digits(bits: &mut Bits<'_>, count: usize, text: &mut Vec<u8>) {
    for start in (0..count).step_by(3) {
        let size = (count - start).min(3);
        let value = bits.take([0, 4, 7, 10][size]);
        text.extend(format!("{value:0size$}").bytes());
    }
}

fn letters(bits: &mut Bits<'_>, count: usize, text: &mut Vec<u8>) {
    let letter = |i: usize| b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:"[i];
    for _ in 0..count / 2 {
        let pair = bits.take(11);
        text.extend([letter(pair / 45), letter(pair % 45)]);
    }
    if count % 2 == 1 {
        text.push(letter(bits.take(6)));
    }
}

fn japanese(bits: &mut Bits<'_>, count: usize, text: &mut Vec<u8>) {
    for _ in 0..count {
        let letter = kanji::letter(bits.take(13) as u32);
        text.extend(letter.to_string().bytes());
    }
}

/// The data, and whether it is marked as UTF-8.
fn text(data: &[u8], version: u8) -> (Vec<u8>, bool) {
    let mut bits = Bits { bytes: data, at: 0 };
    let (mut text, mut marked) = (Vec::new(), false);
    while bits.left() >= 4 {
        let mode = bits.take(4);
        if mode == 0 {
            break;
        }
        if mode == 7 {
            assert_eq!(bits.take(8), 26, "only UTF-8 is marked");
            marked = true;
            continue;
        }
        if mode == 3 {
            bits.take(16); // One of several codes: which one, and the sum.
            continue;
        }
        assert!([1, 2, 4, 8].contains(&mode), "mode {mode}");
        let count = bits.take(length_bits(mode, version));
        match mode {
            1 => digits(&mut bits, count, &mut text),
            2 => letters(&mut bits, count, &mut text),
            8 => japanese(&mut bits, count, &mut text),
            _ => text.extend((0..count).map(|_| bits.take(8) as u8)),
        }
    }
    (text, marked)
}

/// Reads `code` back: its data, and whether it is marked as UTF-8.
///
/// # Panics
///
/// When the code is not in order: the error correction included.
#[allow(unreachable_pub)] // public only while fuzzing
pub fn read(code: &QrCode) -> (Vec<u8>, bool) {
    let (level, mask) = format(code);
    assert_eq!(level, code.level());
    let data = ecc::unprotect(&words(code, mask), code.version(), level);
    text(&data, code.version())
}
