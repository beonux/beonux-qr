// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

use super::*;

#[test]
fn an_error_says_what_is_wrong() {
    let error = QrCode::new(&[0; 3000], EcLevel::L).unwrap_err();
    assert_eq!(error.to_string(), "data too long");
}

#[test]
fn the_example_of_the_standard() {
    // ISO/IEC 18004, annex I: 01234567 in version 1-M, mask 2.
    let (version, words) = bits::encode(b"01234567", EcLevel::M).unwrap();
    let grid = place::Grid::new(version, &ecc::protect(&words, version, EcLevel::M));
    let dark = mask::masked(&grid, EcLevel::M, 2);
    let picture: Vec<String> = dark
        .chunks(21)
        .map(|r| r.iter().map(|d| if *d { '#' } else { '.' }).collect())
        .collect();
    assert_eq!(
        picture,
        [
            "#######..#.##.#######",
            "#.....#..####.#.....#",
            "#.###.#.#.....#.###.#",
            "#.###.#.##....#.###.#",
            "#.###.#.#.###.#.###.#",
            "#.....#.#...#.#.....#",
            "#######.#.#.#.#######",
            "........#..##........",
            "#.#####..#..#.#####..",
            "...#.#.##.#.#..#.##..",
            "..#...##.#.#.#..#####",
            "....#....#.....####..",
            "...######..#.#..#....",
            "........#.#####..##..",
            "#######..##.#.##.....",
            "#.....#.#.#####...#.#",
            "#.###.#.#...#..#.##..",
            "#.###.#.##..#..#.....",
            "#.###.#.#.##.#..#.#..",
            "#.....#........##.##.",
            "#######.####.#..#.#..",
        ]
    );
}

#[test]
fn a_code_knows_its_version_and_level() {
    let code = QrCode::new(&[b'a'; 100], EcLevel::Q).unwrap();
    assert_eq!((code.version(), code.level()), (8, EcLevel::Q));
    assert_eq!(code.width(), 49);
}

#[test]
#[should_panic(expected = "outside the code")]
fn a_module_outside_is_refused() {
    let code = QrCode::new(b"a", EcLevel::L).unwrap();
    let _ = code[(21, 0)];
}

const LEVELS: [EcLevel; 4] = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];

/// Encodes and reads back; nothing when it is too long.
fn round(data: &[u8], level: EcLevel) -> Option<u8> {
    let code = QrCode::new(data, level).ok()?;
    let marked = !data.is_ascii() && core::str::from_utf8(data).is_ok();
    assert_eq!(read::read(&code), (data.to_vec(), marked));
    Some(code.version())
}

/// The most bytes a version holds, and one more for the next version.
#[test]
fn every_version_and_level_reads_back() {
    for level in LEVELS {
        for version in 1..=40 {
            let count = if version < 10 { 1 } else { 2 };
            // Four bits of mode and the count: the last codeword is half used.
            let most = ecc::data_words(version, level) - count - 1;
            assert_eq!(round(&vec![b'q'; most], level), Some(version));
            let next = (version < 40).then_some(version + 1);
            assert_eq!(round(&vec![b'q'; most + 1], level), next);
        }
    }
}

#[test]
fn mixed_data_reads_back() {
    let parts = [
        "2026",
        "HELLO WORLD",
        "https://",
        "é",
        "日本",
        "\0",
        "00",
        "a",
        "%$",
        "😀",
    ];
    let mut seed = 7u32;
    for length in 0..120 {
        let mut next = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (seed >> 16) as usize
        };
        let text: String = (0..length).map(|_| parts[next() % parts.len()]).collect();
        let level = LEVELS[next() % 4];
        assert!(round(text.as_bytes(), level).is_some(), "{text}");
    }
}

#[test]
fn bytes_that_are_no_text_read_back() {
    let all: Vec<u8> = (0..=255).collect();
    for level in LEVELS {
        assert!(round(&all, level).is_some());
        assert!(round(&[0xFF, 0x80], level).is_some());
        assert!(round(&[], level).is_some());
    }
}

/// The inputs of the fuzzer, and each one that ever found a fault. They are
/// not part of the published package.
#[test]
fn stored_inputs_read_back() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/corpus/encode");
    let Ok(files) = std::fs::read_dir(folder) else {
        return;
    };
    for file in files {
        let input = std::fs::read(file.unwrap().path()).unwrap();
        if let Some((level, data)) = input.split_first() {
            round(data, LEVELS[usize::from(level % 4)]);
        }
    }
}
