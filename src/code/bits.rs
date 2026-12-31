// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From bytes to the shortest row of bits, padded to whole codewords.

use super::{ecc, EcLevel, QrError};

/// How a stretch of the data is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Byte,
    Alphanumeric,
    Numeric,
}

const MODES: [Mode; 3] = [Mode::Byte, Mode::Alphanumeric, Mode::Numeric];

const LETTERS: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// "What follows is UTF-8": the ECI mode and its number, 26.
const UTF8: (u32, u32) = (0b0111, 26);
const UTF8_BITS: usize = 12;

/// The versions whose character counts have the same length.
const RANGES: [(u8, u8); 3] = [(1, 9), (10, 26), (27, 40)];

impl Mode {
    fn takes(self, byte: u8) -> bool {
        match self {
            Mode::Byte => true,
            Mode::Alphanumeric => LETTERS.contains(&byte),
            Mode::Numeric => byte.is_ascii_digit(),
        }
    }

    fn indicator(self) -> u32 {
        match self {
            Mode::Byte => 0b0100,
            Mode::Alphanumeric => 0b0010,
            Mode::Numeric => 0b0001,
        }
    }

    /// Bits of the character count in the versions of `RANGES[range]`.
    fn count_bits(self, range: usize) -> usize {
        match self {
            Mode::Byte => [8, 16, 16][range],
            Mode::Alphanumeric => [9, 11, 13][range],
            Mode::Numeric => [10, 12, 14][range],
        }
    }

    /// Sixths of a bit per character: 8, 5.5 and 3 1/3 bits.
    fn sixths(self) -> usize {
        match self {
            Mode::Byte => 48,
            Mode::Alphanumeric => 33,
            Mode::Numeric => 20,
        }
    }

    /// Characters written together, and the bits that 0, 1, 2 or 3 take.
    fn group(self) -> (usize, [usize; 4]) {
        match self {
            Mode::Byte => (1, [0, 8, 0, 0]),
            Mode::Alphanumeric => (2, [0, 6, 11, 0]),
            Mode::Numeric => (3, [0, 4, 7, 10]),
        }
    }

    /// The number a group of characters is written as.
    fn value(self, group: &[u8]) -> u32 {
        let digit = |b: &u8| match self {
            Mode::Byte => u32::from(*b),
            Mode::Alphanumeric => (0u32..)
                .zip(LETTERS)
                .find_map(|(i, l)| (l == b).then_some(i))
                .unwrap_or(0),
            Mode::Numeric => u32::from(b - b'0'),
        };
        let base = match self {
            Mode::Byte => 256,
            Mode::Alphanumeric => 45,
            Mode::Numeric => 10,
        };
        group.iter().fold(0, |sum, b| sum * base + digit(b))
    }

    /// Bits of `length` characters, with the mode and the count before them.
    fn bits(self, length: usize, range: usize) -> usize {
        let (size, bits) = self.group();
        4 + self.count_bits(range) + length / size * bits[size] + bits[length % size]
    }
}

/// A stretch of the data in one mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Segment {
    mode: Mode,
    length: usize,
}

/// A row of bits, the first bit highest.
#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    length: usize,
}

impl Bits {
    fn push(&mut self, value: u32, count: usize) {
        for i in (0..count).rev() {
            if self.length % 8 == 0 {
                self.bytes.push(0);
            }
            if let (Some(last), 1) = (self.bytes.last_mut(), value >> i & 1) {
                *last |= 0x80 >> (self.length % 8);
            }
            self.length += 1;
        }
    }
}

/// The modes that write `data` in the fewest bits, one per byte.
///
/// `cost[m]` is what the data so far takes when the next byte is written in
/// mode `m`, in sixths of a bit; `from[i][m]` is the mode of byte `i` on the
/// cheapest way there.
fn modes(data: &[u8], range: usize) -> Vec<Mode> {
    let head = MODES.map(|m| (4 + m.count_bits(range)) * 6);
    let mut cost = head.map(Some);
    let mut from = Vec::with_capacity(data.len());
    for &byte in data {
        let mut next = [None; 3];
        for (m, mode) in MODES.iter().enumerate() {
            if mode.takes(byte) {
                next[m] = cost[m].map(|c| c + mode.sixths());
            }
        }
        let (moved, origin) = switch(next, head);
        cost = moved;
        from.push(origin);
    }
    walk_back(&from, cheapest(cost))
}

/// Lets every mode begin after the cheapest other one, if that is cheaper
/// than going on. Bits are whole at the end of a stretch.
fn switch(kept: [Option<usize>; 3], head: [usize; 3]) -> ([Option<usize>; 3], [usize; 3]) {
    let mut cost = kept;
    let mut origin = [0, 1, 2];
    for (from, spent) in kept.iter().enumerate() {
        let Some(spent) = spent else { continue };
        for to in 0..3 {
            let new = spent.div_ceil(6) * 6 + head[to];
            if cost[to].is_none_or(|c| new < c) {
                cost[to] = Some(new);
                origin[to] = from;
            }
        }
    }
    (cost, origin)
}

fn cheapest(cost: [Option<usize>; 3]) -> usize {
    (0..3)
        .min_by_key(|&m| cost[m].unwrap_or(usize::MAX))
        .unwrap_or(0)
}

fn walk_back(from: &[[usize; 3]], end: usize) -> Vec<Mode> {
    let mut mode = end;
    let mut modes: Vec<Mode> = from
        .iter()
        .rev()
        .map(|origin| {
            mode = origin[mode];
            MODES[mode]
        })
        .collect();
    modes.reverse();
    modes
}

fn segments(data: &[u8], range: usize) -> Vec<Segment> {
    let mut found: Vec<Segment> = Vec::new();
    for mode in modes(data, range) {
        match found.last_mut() {
            Some(last) if last.mode == mode => last.length += 1,
            _ => found.push(Segment { mode, length: 1 }),
        }
    }
    found
}

/// Whether a scanner needs to be told that this is UTF-8.
fn needs_mark(data: &[u8]) -> bool {
    !data.is_ascii() && core::str::from_utf8(data).is_ok()
}

/// The smallest version for `data`, and its codewords before the error
/// correction.
pub(super) fn encode(data: &[u8], level: EcLevel) -> Result<(u8, Vec<u8>), QrError> {
    let mark = needs_mark(data);
    // The largest code holds 7089 digits: do not weigh modes for more.
    if data.len() > 7089 {
        return Err(QrError::DataTooLong);
    }
    for (range, (first, last)) in RANGES.into_iter().enumerate() {
        let segments = segments(data, range);
        let need = segments
            .iter()
            .map(|s| s.mode.bits(s.length, range))
            .sum::<usize>()
            + if mark { UTF8_BITS } else { 0 };
        let fits = |v: &u8| need <= ecc::data_words(*v, level) * 8;
        if let Some(version) = (first..=last).find(fits) {
            let bits = write(data, &segments, range, mark);
            return Ok((version, pad(bits, ecc::data_words(version, level))));
        }
    }
    Err(QrError::DataTooLong)
}

/// The codewords of `data` in a given version, and how many of them a scanner
/// reads before it stops.
pub(super) fn encode_in(
    data: &[u8],
    version: u8,
    level: EcLevel,
) -> Result<(Vec<u8>, usize), QrError> {
    let (least, _) = encode(data, level)?;
    if least > version {
        return Err(QrError::DataTooLong);
    }
    let range = RANGES.iter().filter(|(_, last)| *last < version).count();
    let bits = write(data, &segments(data, range), range, needs_mark(data));
    let words = ecc::data_words(version, level);
    let used = (bits.length + 4).div_ceil(8).min(words);
    Ok((pad(bits, words), used))
}

#[allow(clippy::cast_possible_truncation)] // at most 7089 characters
fn write(data: &[u8], segments: &[Segment], range: usize, mark: bool) -> Bits {
    let mut bits = Bits::default();
    if mark {
        bits.push(UTF8.0, 4);
        bits.push(UTF8.1, 8);
    }
    let mut rest = data;
    for segment in segments {
        let (now, later) = rest.split_at(segment.length);
        rest = later;
        bits.push(segment.mode.indicator(), 4);
        bits.push(now.len() as u32, segment.mode.count_bits(range));
        let (size, lengths) = segment.mode.group();
        for group in now.chunks(size) {
            bits.push(segment.mode.value(group), lengths[group.len()]);
        }
    }
    bits
}

/// Ends the row with up to four zeros, fills the byte, and fills the rest
/// with the two bytes the standard names.
fn pad(mut bits: Bits, words: usize) -> Vec<u8> {
    let end = (words * 8 - bits.length).min(4);
    bits.push(0, end);
    let mut bytes = bits.bytes;
    let filled = bytes.len();
    bytes.extend([0xEC, 0x11].iter().cycle().take(words - filled));
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The best split by trying every one: slow, and certain.
    fn shortest(data: &[u8], range: usize) -> usize {
        fn go(data: &[u8], range: usize, memo: &mut [Option<usize>]) -> usize {
            if data.is_empty() {
                return 0;
            }
            if let Some(known) = memo[data.len()] {
                return known;
            }
            let mut best = usize::MAX;
            for mode in MODES {
                let run = data.iter().take_while(|b| mode.takes(**b)).count();
                for n in 1..=run {
                    best = best.min(mode.bits(n, range) + go(&data[n..], range, memo));
                }
            }
            memo[data.len()] = Some(best);
            best
        }
        go(data, range, &mut vec![None; data.len() + 1])
    }

    fn cost(data: &[u8], range: usize) -> usize {
        segments(data, range)
            .iter()
            .map(|s| s.mode.bits(s.length, range))
            .sum()
    }

    #[test]
    fn no_other_split_is_shorter() {
        let alphabet = b"019AZ%ab\xff";
        let mut seed = 1u32;
        for length in 0..60 {
            for range in 0..3 {
                let data: Vec<u8> = (0..length)
                    .map(|i| {
                        // Runs, because single changes never pay off.
                        if i % 5 == 0 {
                            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                        }
                        alphabet[(seed >> 16) as usize % alphabet.len()]
                    })
                    .collect();
                assert_eq!(cost(&data, range), shortest(&data, range), "{data:?}");
            }
        }
    }

    #[test]
    fn the_words_are_those_of_the_example() {
        // ISO/IEC 18004, annex I: 01234567 in version 1-M.
        let (version, words) = encode(b"01234567", EcLevel::M).unwrap();
        assert_eq!(version, 1);
        assert_eq!(
            words,
            [
                0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11,
                0xEC, 0x11
            ]
        );
    }

    #[test]
    fn only_text_beyond_ascii_is_marked() {
        assert!(!needs_mark(b"plain"));
        assert!(needs_mark("Genève".as_bytes()));
        assert!(!needs_mark(&[0xFF, 0xFE]), "not UTF-8 at all");
    }

    #[test]
    fn the_largest_data_fits_and_one_more_does_not() {
        for (level, digits, letters, bytes) in [
            (EcLevel::L, 7089, 4296, 2953),
            (EcLevel::M, 5596, 3391, 2331),
            (EcLevel::Q, 3993, 2420, 1663),
            (EcLevel::H, 3057, 1852, 1273),
        ] {
            for (byte, most) in [(b'7', digits), (b'A', letters), (b'a', bytes)] {
                assert_eq!(encode(&vec![byte; most], level).unwrap().0, 40);
                let more = encode(&vec![byte; most + 1], level);
                assert_eq!(more.unwrap_err(), QrError::DataTooLong);
            }
        }
    }
}
