// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every version and level against an encoder that is not ours. The reader in
//! the other tests takes its tables from the encoder it checks, so a wrong
//! entry there would be wrong twice and pass.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::{Color, EcLevel, QrCode, Wishes};

/// The FNV-1a sum of the modules, row by row.
fn sum(code: &QrCode) -> u32 {
    let side = code.width();
    (0..side * side).fold(0x811c_9dc5, |sum: u32, i| {
        let dark = code[(i % side, i / side)] == Color::Dark;
        (sum ^ u32::from(dark)).wrapping_mul(0x0100_0193)
    })
}

fn level(name: &str) -> EcLevel {
    match name {
        "L" => EcLevel::L,
        "M" => EcLevel::M,
        "Q" => EcLevel::Q,
        _ => EcLevel::H,
    }
}

/// The letters that the Japanese texts of the outside codes repeat.
const JAPANESE: &str = "点茗東京都渋谷区日本語";

#[test]
fn micro_codes_and_japanese_ones_equal_other_encoders() {
    let lines = include_str!("fixtures/others.txt").lines();
    let mut compared = 0;
    for line in lines.filter(|l| !l.starts_with('#')) {
        let words: Vec<&str> = line.split(' ').collect();
        let micro = words[0] == "micro";
        let text = match words[3].parse() {
            Ok(letters) if !micro => JAPANESE.chars().cycle().take(letters).collect(),
            _ => words[3].to_string(),
        };
        let wishes = Wishes {
            least_version: words[1].parse().unwrap(),
            kanji: true,
            micro,
            ..Wishes::default()
        };
        let made = |mask| {
            let wishes = Wishes { mask, ..wishes };
            QrCode::with(text.as_bytes(), level(words[2]), &wishes).unwrap()
        };
        for (mask, wanted) in (0..if micro { 4 } else { 8 }).zip(&words[4..]) {
            let code = made(Some(mask));
            assert_eq!(
                (code.version(), code.is_micro()),
                (wishes.least_version, micro)
            );
            assert_eq!(
                format!("{:08x}", sum(&code)),
                *wanted,
                "mask {mask} of {line}"
            );
            compared += 1;
        }
        if micro {
            assert_eq!(
                made(None),
                made(words[8].parse().ok()),
                "the best mask of {line}"
            );
        }
    }
    assert_eq!(compared, 416);
}

#[test]
fn every_version_and_level_equals_another_encoder() {
    let lines = include_str!("fixtures/reference.txt").lines();
    let mut compared = 0;
    for line in lines.filter(|l| !l.starts_with('#')) {
        let words: Vec<&str> = line.split(' ').collect();
        let version: usize = words[0].parse().unwrap();
        let most = words[2].parse().unwrap();
        let level = level(words[1]);
        let data: Vec<u8> = (b'a'..=b'z').cycle().take(most).collect();
        let code = QrCode::new(&data, level).unwrap();
        assert_eq!(code.width(), 17 + 4 * version, "{line}");
        // Which of the eight masks is best is for each encoder to say.
        let ours = format!("{:08x}", sum(&code));
        assert!(
            words[3..].contains(&ours.as_str()),
            "{ours} is not in {line}"
        );
        compared += 1;
    }
    assert_eq!(compared, 160);
}
