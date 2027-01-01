// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Error correction: Reed-Solomon over the field of 256 elements.

use super::{place, step::step, EcLevel};

/// Error correction codewords in each block, by level and version
/// (ISO/IEC 18004, table 9).
#[rustfmt::skip]
const WORDS: [[u8; 40]; 4] = [
    [7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28,
     28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26,
     26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
    [13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30,
     28, 30, 30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28,
     30, 24, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
];

/// Blocks the data is split into, by level and version (table 9).
#[rustfmt::skip]
const BLOCKS: [[u8; 40]; 4] = [
    [1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8,
     8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25],
    [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16,
     17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49],
    [1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20,
     23, 23, 25, 27, 29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68],
    [1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25,
     25, 34, 30, 32, 35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81],
];

/// Powers of 2 in the field, twice over, so that a sum of two logarithms
/// needs no division; and the logarithms.
const FIELD: ([u8; 510], [u8; 256]) = field();

#[allow(clippy::cast_possible_truncation)] // both stay below 256
const fn field() -> ([u8; 510], [u8; 256]) {
    let (mut power, mut log) = ([0; 510], [0; 256]);
    let (mut value, mut i) = (1, 0);
    while i < 255 {
        power[i] = value as u8;
        power[i + 255] = value as u8;
        log[value as usize] = i as u8;
        value = step(value, 7, 0x11D);
        i += 1;
    }
    (power, log)
}

fn times(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        return 0;
    }
    FIELD.0[usize::from(FIELD.1[usize::from(a)]) + usize::from(FIELD.1[usize::from(b)])]
}

/// Error correction codewords per block, and blocks.
fn shape(version: u8, level: EcLevel) -> (usize, usize) {
    let (l, v) = (level as usize, usize::from(version - 1));
    (usize::from(WORDS[l][v]), usize::from(BLOCKS[l][v]))
}

/// Codewords left for the data.
pub(super) fn data_words(version: u8, level: EcLevel) -> usize {
    let (words, blocks) = shape(version, level);
    place::words(version) - words * blocks
}

/// The generator polynomial of `degree`, without its leading 1.
fn generator(degree: usize) -> Vec<u8> {
    let mut poly = vec![0; degree];
    poly[degree - 1] = 1;
    let mut root = 1;
    for _ in 0..degree {
        for i in 0..degree {
            let next = poly.get(i + 1).copied().unwrap_or(0);
            poly[i] = times(poly[i], root) ^ next;
        }
        root = times(root, 2);
    }
    poly
}

/// What is left of `data` after division by the generator.
fn remainder(data: &[u8], generator: &[u8]) -> Vec<u8> {
    let mut rest = vec![0; generator.len()];
    for byte in data {
        let factor = byte ^ rest[0];
        rest[0] = 0;
        rest.rotate_left(1);
        for (r, g) in rest.iter_mut().zip(generator) {
            *r ^= times(*g, factor);
        }
    }
    rest
}

/// The `count` error correction codewords of one block.
pub(super) fn checks(data: &[u8], count: usize) -> Vec<u8> {
    remainder(data, &generator(count))
}

/// Adds the error correction and interleaves the blocks. The later blocks
/// are one longer when the data does not divide evenly.
pub(super) fn protect(data: &[u8], version: u8, level: EcLevel) -> Vec<u8> {
    let (words, count) = shape(version, level);
    let (short, longer) = (data.len() / count, data.len() % count);
    let (first, second) = data.split_at(short * (count - longer));
    let blocks: Vec<&[u8]> = first
        .chunks(short)
        .chain(second.chunks(short + 1))
        .collect();
    let generator = generator(words);
    let checks: Vec<Vec<u8>> = blocks.iter().map(|b| remainder(b, &generator)).collect();
    let mut mixed = Vec::with_capacity(place::words(version));
    for i in 0..=short {
        mixed.extend(blocks.iter().filter_map(|b| b.get(i)));
    }
    for i in 0..words {
        mixed.extend(checks.iter().map(|c| c[i]));
    }
    mixed
}

/// Codewords that each block can repair, wherever they are wrong.
pub(super) fn repairs(version: u8, level: EcLevel) -> usize {
    shape(version, level).0 / 2
}

/// The block that each codeword belongs to, in the order of [`protect`].
pub(super) fn owners(version: u8, level: EcLevel) -> Vec<usize> {
    let (_, count) = shape(version, level);
    let total = data_words(version, level);
    let whole = total - total % count;
    let data = (0..whole).map(|i| i % count);
    let longer = count - total % count..count;
    let checks = (total..place::words(version)).map(|i| (i - total) % count);
    data.chain(longer).chain(checks).collect()
}

/// Undoes [`protect`], and checks every block.
#[cfg(any(test, fuzzing))]
pub(super) fn unprotect(mixed: &[u8], version: u8, level: EcLevel) -> Vec<u8> {
    let (words, count) = shape(version, level);
    let total = data_words(version, level);
    let (short, longer) = (total / count, total % count);
    let mut blocks = vec![Vec::new(); count];
    let whole = short * count;
    for (i, word) in mixed[..whole].iter().enumerate() {
        blocks[i % count].push(*word);
    }
    for (i, word) in mixed[whole..total].iter().enumerate() {
        blocks[count - longer + i].push(*word);
    }
    for (i, block) in blocks.iter().enumerate() {
        let checks: Vec<u8> = mixed[total + i..].iter().copied().step_by(count).collect();
        assert_eq!(checks, remainder(block, &generator(words)), "block {i}");
    }
    blocks.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: [EcLevel; 4] = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];

    #[test]
    fn logarithm_and_power_undo_each_other() {
        let (power, log) = field();
        assert_eq!((power, log), FIELD);
        assert!((1..=255u8).all(|v| power[usize::from(log[usize::from(v)])] == v));
    }

    #[test]
    fn the_checks_are_those_of_the_example() {
        // ISO/IEC 18004, annex I: 01234567 in version 1-M.
        let data = [
            0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11,
            0xEC, 0x11,
        ];
        let checks = [0xA5, 0x24, 0xD4, 0xC1, 0xED, 0x36, 0xC7, 0x87, 0x2C, 0x55];
        assert_eq!(remainder(&data, &generator(10)), checks);
        assert_eq!(protect(&data, 1, EcLevel::M), [&data[..], &checks].concat());
    }

    /// A block with its checks is a multiple of the generator: every root of
    /// the generator is a root of it.
    #[test]
    fn every_block_divides_evenly() {
        for degree in 7..=30 {
            let data: Vec<u8> = (0..100u8).map(|i| i.wrapping_mul(37)).collect();
            let whole = [data.clone(), remainder(&data, &generator(degree))].concat();
            let mut root = 1;
            for _ in 0..degree {
                let value = whole.iter().fold(0, |sum, w| times(sum, root) ^ w);
                assert_eq!(value, 0);
                root = times(root, 2);
            }
        }
    }

    #[test]
    fn data_and_checks_fill_every_version() {
        for version in 1..=40 {
            for level in LEVELS {
                let words = data_words(version, level);
                let data = vec![1; words];
                assert_eq!(protect(&data, version, level).len(), place::words(version));
                let (_, blocks) = shape(version, level);
                assert!(words / blocks >= 9, "no block is almost empty");
            }
        }
    }

    fn proof(name: &str) -> String {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/proofs/QrcProofs");
        std::fs::read_to_string(format!("{folder}/{name}.lean")).unwrap()
    }

    /// The proofs in Lean are about these tables, so they must be the same.
    #[test]
    fn the_proofs_speak_of_these_tables() {
        let lean = proof("Field");
        let written = |name: &str| {
            let start = format!("def {name} : Nat := 0x");
            let digits = lean.lines().find_map(|line| line.strip_prefix(&start));
            digits.unwrap().trim_start_matches('0').to_owned()
        };
        let table = |bytes: &[u8]| {
            let digits: String = bytes.iter().rev().map(|b| format!("{b:02x}")).collect();
            digits.trim_start_matches('0').to_owned()
        };
        assert_eq!(written("powers"), table(&FIELD.0));
        assert_eq!(written("logs"), table(&FIELD.1));
    }

    /// And about these generators, one line each, from degree 5 to 30.
    #[test]
    fn the_proofs_speak_of_these_generators() {
        let lean = proof("Checks");
        let (_, list) = lean.split_once("def generators").unwrap();
        let (_, list) = list.split_once(":= [\n").unwrap();
        let (list, _) = list.split_once("\n]").unwrap();
        let ours: Vec<String> = (5..=30).map(|d| format!("  {:?}", generator(d))).collect();
        assert_eq!(list, ours.join(",\n"));
        let large = WORDS.as_flattened().iter().map(|words| usize::from(*words));
        let mut used = large.chain(crate::code::micro::check_words());
        assert!(used.all(|words| (5..=30).contains(&words)));
    }
}
