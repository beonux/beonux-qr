// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every kind of code there is: each version and level, Micro QR, Kanji, each
//! mask, one text in several codes, and the reasons why a code is refused.
//!
//! Run: `cargo run --example kinds`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::{Color, EcLevel, QRCode, QrCode, QrError, Wishes};

const LEVELS: [EcLevel; 4] = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];

/// What a code is, in one line.
fn about(code: &QrCode) -> String {
    let places = (0..code.width()).flat_map(|y| (0..code.width()).map(move |x| (x, y)));
    let dark = places.filter(|at| code[*at] == Color::Dark).count();
    let (kind, number) = if code.is_micro() {
        ("M", "Micro QR")
    } else {
        ("", "QR")
    };
    let (version, width) = (code.version(), code.width());
    let level = code.level();
    format!("{number} {kind}{version} at level {level:?}: {width} modules wide, {dark} dark")
}

/// The 40 versions at the 4 levels.
fn every_version() -> Result<(), QrError> {
    for least_version in 1..=40 {
        for level in LEVELS {
            let wishes = Wishes {
                least_version,
                ..Wishes::default()
            };
            let code = QrCode::with(b"SHELF 12", level, &wishes)?;
            assert_eq!((code.version(), code.level()), (least_version, level));
            assert_eq!(code.width(), 17 + 4 * usize::from(least_version));
        }
    }
    println!("QR versions 1 to 40 at the levels L, M, Q and H: 160 codes");
    Ok(())
}

/// The three Micro versions, which grow with the text. They have no level H.
fn micro() -> Result<(), QrError> {
    let micro = Wishes {
        micro: true,
        ..Wishes::default()
    };
    for text in ["7", "PART 7", "https://a.io"] {
        println!(
            "{text}: {}",
            about(&QrCode::with(text.as_bytes(), EcLevel::L, &micro)?)
        );
    }
    let refused = QrCode::with(b"7", EcLevel::H, &micro);
    println!("Micro QR at level H: {}", refused.unwrap_err());
    Ok(())
}

/// The smallest code for each kind of text: the library finds the modes.
fn modes() -> Result<(), QrError> {
    let kanji = Wishes {
        kanji: true,
        ..Wishes::default()
    };
    for (kind, text, wishes) in [
        ("Digits", "0123456789012345", Wishes::default()),
        ("Capitals", "HTTPS://BEONUX.COM", Wishes::default()),
        ("Bytes", "https://beonux.com", Wishes::default()),
        ("UTF-8", "Zoë, 東京都", Wishes::default()),
        ("Kanji", "東京都千代田区", kanji),
    ] {
        let code = QRCode::from_string(text.to_string()).with_wishes(wishes);
        println!("{kind}: {}", about(&code.try_to_qrcode()?));
    }
    Ok(())
}

/// A mask by its number, and the highest level that costs no room.
fn wishes() -> Result<(), QrError> {
    let masks = (0..8).map(|mask| {
        let wishes = Wishes {
            mask: Some(mask),
            ..Wishes::default()
        };
        QrCode::with(b"https://beonux.com", EcLevel::M, &wishes)
    });
    println!(
        "{} codes, one for each mask",
        masks.collect::<Result<Vec<_>, _>>()?.len()
    );
    let strongest = Wishes {
        strongest: true,
        ..Wishes::default()
    };
    let code = QrCode::with(b"SHELF 12", EcLevel::L, &strongest)?;
    println!("The highest level without more room: {}", about(&code));
    Ok(())
}

fn main() -> Result<(), QrError> {
    every_version()?;
    micro()?;
    modes()?;
    wishes()?;

    // A scanner joins these again, in any order.
    let long = "A text that is too long for one small label. ".repeat(6);
    let codes = QrCode::split(long.as_bytes(), EcLevel::M, 6)?;
    println!(
        "One text in {} codes of version {}",
        codes.len(),
        codes[0].version()
    );

    let too_long = QrCode::new(&[b'a'; 3_000], EcLevel::L);
    println!("3,000 bytes: {}", too_long.unwrap_err());
    Ok(())
}
