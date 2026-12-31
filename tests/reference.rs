// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every version and level against an encoder that is not ours. The reader in
//! the other tests takes its tables from the encoder it checks, so a wrong
//! entry there would be wrong twice and pass.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::{Color, EcLevel, QrCode};

/// The FNV-1a sum of the modules, row by row.
fn sum(code: &QrCode) -> u32 {
    let side = code.width();
    (0..side * side).fold(0x811c_9dc5, |sum: u32, i| {
        let dark = code[(i % side, i / side)] == Color::Dark;
        (sum ^ u32::from(dark)).wrapping_mul(0x0100_0193)
    })
}

#[test]
fn every_version_and_level_equals_another_encoder() {
    let lines = include_str!("fixtures/reference.txt").lines();
    let mut compared = 0;
    for line in lines.filter(|l| !l.starts_with('#')) {
        let words: Vec<&str> = line.split(' ').collect();
        let version: usize = words[0].parse().unwrap();
        let most = words[2].parse().unwrap();
        let level = match words[1] {
            "L" => EcLevel::L,
            "M" => EcLevel::M,
            "Q" => EcLevel::Q,
            _ => EcLevel::H,
        };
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
