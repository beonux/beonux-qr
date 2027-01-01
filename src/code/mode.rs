// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The four ways to write a stretch of the data, and what each takes.

use super::kanji::{self, Place};

/// How a stretch of the data is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Byte,
    Alphanumeric,
    Numeric,
    Kanji,
}

pub(super) const MODES: [Mode; 4] = [Mode::Byte, Mode::Alphanumeric, Mode::Numeric, Mode::Kanji];

const LETTERS: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// Sizes are the three ranges of versions, and then M1 to M4, the versions
/// of Micro QR codes: M1 is this number and 1.
pub(super) const MICRO: usize = 2;

/// Bits of the character count, by size: `None` where the mode is missing.
type Counts = [Option<usize>; 7];

impl Mode {
    /// Whether a byte that stands at `place` can be written in this mode.
    pub(super) fn takes(self, byte: u8, place: Place) -> bool {
        match self {
            Mode::Byte => true,
            Mode::Alphanumeric => LETTERS.contains(&byte),
            Mode::Numeric => byte.is_ascii_digit(),
            Mode::Kanji => place != Place::Out,
        }
    }

    /// The number of the mode, and its length in bits.
    pub(super) fn indicator(self, size: usize) -> (u32, usize) {
        let (large, micro) = match self {
            Mode::Byte => (0b0100, 2),
            Mode::Alphanumeric => (0b0010, 1),
            Mode::Numeric => (0b0001, 0),
            Mode::Kanji => (0b1000, 3),
        };
        match size.checked_sub(MICRO) {
            Some(version) if version > 0 => (micro, version - 1),
            _ => (large, 4),
        }
    }

    pub(super) fn count_bits(self, size: usize) -> Option<usize> {
        const BYTE: Counts = [Some(8), Some(16), Some(16), None, None, Some(4), Some(5)];
        const LETTER: Counts = [Some(9), Some(11), Some(13), None, Some(3), Some(4), Some(5)];
        const DIGIT: Counts = [
            Some(10),
            Some(12),
            Some(14),
            Some(3),
            Some(4),
            Some(5),
            Some(6),
        ];
        const KANJI: Counts = [Some(8), Some(10), Some(12), None, None, Some(3), Some(4)];
        match self {
            Mode::Byte => BYTE[size],
            Mode::Alphanumeric => LETTER[size],
            Mode::Numeric => DIGIT[size],
            Mode::Kanji => KANJI[size],
        }
    }

    /// Bits before the characters: the mode and their count.
    pub(super) fn head(self, size: usize) -> Option<usize> {
        let count = self.count_bits(size)?;
        Some(self.indicator(size).1 + count)
    }

    /// Sixths of a bit for each byte: 8, 5.5, 3 1/3 and 4 1/3 bits.
    pub(super) fn sixths(self) -> usize {
        match self {
            Mode::Byte => 48,
            Mode::Alphanumeric => 33,
            Mode::Numeric => 20,
            Mode::Kanji => 26,
        }
    }

    /// Bytes written together, and the bits that 0, 1, 2 or 3 of them take.
    pub(super) fn group(self) -> (usize, [usize; 4]) {
        match self {
            Mode::Byte => (1, [0, 8, 0, 0]),
            Mode::Alphanumeric => (2, [0, 6, 11, 0]),
            Mode::Numeric => (3, [0, 4, 7, 10]),
            Mode::Kanji => (3, [0, 0, 0, 13]),
        }
    }

    /// The number a group of characters is written as.
    pub(super) fn value(self, group: &[u8]) -> u32 {
        let letter = |b: &u8| {
            (0u32..)
                .zip(LETTERS)
                .find_map(|(i, l)| (l == b).then_some(i))
        };
        let sum =
            |base: u32, digit: fn(u8) -> u32| group.iter().fold(0, |sum, b| sum * base + digit(*b));
        match self {
            Mode::Byte => sum(256, u32::from),
            Mode::Numeric => sum(10, |b| u32::from(b - b'0')),
            Mode::Kanji => kanji::value(group),
            Mode::Alphanumeric => group
                .iter()
                .filter_map(letter)
                .fold(0, |sum, l| sum * 45 + l),
        }
    }

    /// Bits of `length` bytes, without the mode and the count before them.
    pub(super) fn bits(self, length: usize) -> usize {
        let (group, bits) = self.group();
        length / group * bits[group] + bits[length % group]
    }

    /// Characters in `length` bytes.
    pub(super) fn characters(self, length: usize) -> usize {
        if self == Mode::Kanji {
            length / 3
        } else {
            length
        }
    }
}
