// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

use super::*;

#[test]
fn an_error_says_what_is_wrong() {
    let error = QrCode::new(&[0; 3000], EcLevel::L).unwrap_err();
    assert_eq!(error.to_string(), "data too long");
}

#[test]
fn the_picture_is_that_of_the_example() {
    // ISO/IEC 18004, annex I: 01234567 in version 1-M, mask 2.
    let (version, words) = bits::encode(&bits::Text::new(b"01234567"), EcLevel::M, 1).unwrap();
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
    for file in std::fs::read_dir(folder).into_iter().flatten() {
        let input = std::fs::read(file.unwrap().path()).unwrap();
        let (level, data) = input.split_first().unwrap();
        round(data, LEVELS[usize::from(level % 4)]);
    }
}

/// Every version, level and mask that can be asked for is what comes out.
#[test]
fn wishes_are_kept() {
    for version in [1, 6, 7, 40] {
        for mask in 0..8 {
            let wishes = Wishes {
                least_version: version,
                mask: Some(mask),
                strongest: true,
                ..Wishes::default()
            };
            let code = QrCode::with(b"Shelf 7", EcLevel::L, &wishes).unwrap();
            assert_eq!((code.version(), code.level()), (version, EcLevel::H));
            assert_eq!(read::read(&code).0, b"Shelf 7");
        }
    }
    let strongest = Wishes {
        strongest: true,
        ..Wishes::default()
    };
    for length in 1..200 {
        let data = vec![b'a'; length];
        let plain = QrCode::new(&data, EcLevel::L).unwrap();
        let strong = QrCode::with(&data, EcLevel::L, &strongest).unwrap();
        assert_eq!(strong.version(), plain.version(), "{length}");
        let above = [EcLevel::M, EcLevel::Q, EcLevel::H];
        let next = above.into_iter().find(|level| *level > strong.level());
        let next = next.map(|level| QrCode::new(&data, level).unwrap().version());
        assert!(next.is_none_or(|next| next > plain.version()), "{length}");
    }
}

#[test]
fn a_wish_that_cannot_be_met_is_an_error() {
    let with = |least_version, mask, micro| {
        let wishes = Wishes {
            least_version,
            mask,
            micro,
            ..Wishes::default()
        };
        QrCode::with(b"text", EcLevel::L, &wishes).map(|code| code.version())
    };
    assert_eq!(with(41, None, false), Err(QrError::NoSuchVersion));
    assert_eq!(with(5, None, true), Err(QrError::NoSuchVersion));
    assert_eq!(with(0, Some(8), false), Err(QrError::NoSuchMask));
    assert_eq!(with(0, Some(4), true), Err(QrError::NoSuchMask));
    assert_eq!(with(0, Some(3), true), Ok(3));
    let said = [QrError::NoSuchVersion, QrError::NoSuchMask].map(|e| e.to_string());
    assert_eq!(said, ["there is no such version", "there is no such mask"]);
}

#[test]
fn a_micro_code_holds_only_what_it_can_say() {
    let micro = |text: &str, level, strongest| {
        let wishes = Wishes {
            micro: true,
            kanji: true,
            strongest,
            ..Wishes::default()
        };
        QrCode::with(text.as_bytes(), level, &wishes)
    };
    let code = micro("12345", EcLevel::L, true).unwrap();
    assert_eq!(
        (code.version(), code.level(), code.width()),
        (2, EcLevel::M, 13)
    );
    assert!(code.is_micro());
    assert!(micro("東京", EcLevel::L, false).is_ok());
    for (text, level) in [
        ("é", EcLevel::L),
        ("12345", EcLevel::H),
        ("123456789012345678901234567890123456", EcLevel::L),
    ] {
        assert_eq!(
            micro(text, level, false),
            Err(QrError::DataTooLong),
            "{text}"
        );
    }
}

#[test]
fn japanese_text_takes_less_room_and_reads_back() {
    let kanji = Wishes {
        kanji: true,
        ..Wishes::default()
    };
    for text in [
        "東京都渋谷区".repeat(6),
        "Tokyo 東京 é 点, 2027".to_string(),
    ] {
        let code = QrCode::with(text.as_bytes(), EcLevel::M, &kanji).unwrap();
        assert_eq!(read::read(&code).0, text.as_bytes());
        let plain = QrCode::new(text.as_bytes(), EcLevel::M).unwrap();
        assert!(code.version() <= plain.version());
    }
    let long = "東京都渋谷区".repeat(6);
    let made = |wishes| QrCode::with(long.as_bytes(), EcLevel::M, wishes).unwrap();
    assert_eq!(
        [made(&kanji), made(&Wishes::default())].map(|c| c.version()),
        [4, 7]
    );
}

#[test]
fn split_codes_read_back_in_order_and_cut_no_letter() {
    let text = "Größe 12, ".repeat(40);
    let codes = QrCode::split(text.as_bytes(), EcLevel::M, 6).unwrap();
    assert!(codes.len() > 1 && codes.iter().all(|code| code.version() == 6));
    let parts: Vec<Vec<u8>> = codes.iter().map(|code| read::read(code).0).collect();
    assert_eq!(parts.concat(), text.as_bytes());
    assert!(parts.iter().all(|part| std::str::from_utf8(part).is_ok()));

    let bytes: Vec<u8> = (0..=255).cycle().take(900).collect();
    let codes = QrCode::split(&bytes, EcLevel::L, 10).unwrap();
    let parts: Vec<Vec<u8>> = codes.iter().map(|code| read::read(code).0).collect();
    assert_eq!(parts.concat(), bytes);

    assert_eq!(QrCode::split(b"short", EcLevel::L, 3).unwrap().len(), 1);
    let split = |length, version| QrCode::split(&vec![b'a'; length], EcLevel::H, version);
    assert_eq!(split(9, 41), Err(QrError::NoSuchVersion));
    assert_eq!(split(500, 1), Err(QrError::DataTooLong));
}
