// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A label for a till and for a shopper: a GS1 Digital Link, with batch and
//! last day. The same address can lead to a digital product passport.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::design::{Design, Palette};
use qrc::payload::ProductLink;
use qrc::QRCode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let link = ProductLink::new("https://id.example.com", "9506000134352")
        .batch("ABC123")
        .expires("271231")
        .to_link()?;
    println!("{link}");

    // A mistyped number is found before anything is printed.
    let typo = ProductLink::new("https://id.example.com", "9506000134353").to_link();
    println!("{}", typo.unwrap_err());

    let design = Design {
        palette: Palette::of([0x17, 0x59, 0x33]),
        caption: "Where it comes from".to_string(),
        ..Design::default()
    };
    let file = std::env::temp_dir().join("qrc-product-label.svg");
    std::fs::write(
        &file,
        QRCode::from_string(link).designed(&design)?.to_svg(600),
    )?;
    println!("{}", file.display());
    Ok(())
}
