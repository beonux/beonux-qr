// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A logo in the middle of a code. The code grows until the logo hides at most
//! half of what the error correction can repair.
//!
//! Run: `cargo run --example logo`, or `cargo run --example logo -- my.png`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{ImageFormat, Rgba, RgbaImage};
use qrc::design::{Design, Eyes, Logo, Palette};
use qrc::{ModuleShape, QRCode};
use std::io::Cursor;

/// A disc, for when no file is named.
fn disc() -> Result<Vec<u8>, image::ImageError> {
    let picture = RgbaImage::from_fn(256, 256, |x, y| {
        let (x, y) = (f64::from(x) - 127.5, f64::from(y) - 127.5);
        let inside = x.hypot(y) < 127.0;
        Rgba([0xB8, 0x32, 0x5A, if inside { 255 } else { 0 }])
    });
    let mut file = Cursor::new(Vec::new());
    picture.write_to(&mut file, ImageFormat::Png)?;
    Ok(file.into_inner())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = match std::env::args().nth(1) {
        Some(path) => std::fs::read(path)?,
        None => disc()?,
    };
    draw(Logo::new(&file)?)?;
    let no_picture = Logo::new(b"not a picture").map(|_| ());
    println!("A file that is no picture: {}", no_picture.unwrap_err());
    Ok(())
}

/// Draws a code with the logo, and says what the logo costs.
fn draw(logo: Logo) -> Result<(), Box<dyn std::error::Error>> {
    let design = Design {
        logo: Some(logo),
        palette: Palette::named("beonux-indigo").ok_or("no such palette")?,
        modules: Some(ModuleShape::RoundedSquare),
        eyes: Eyes::Rounded,
        title: "The way to example.com".to_string(),
        transparent: true,
        ..Design::default()
    };
    let code = QRCode::from_string("https://example.com".to_string());
    let plain = code.designed(&Design::default())?;
    let carrying = code.designed(&design)?;
    println!(
        "{} modules wide with its border, and {} with a logo",
        plain.modules_wide(),
        carrying.modules_wide()
    );
    let path = std::env::temp_dir().join("qrc-logo.svg");
    std::fs::write(&path, carrying.to_svg(600))?;
    println!("{}", path.display());
    Ok(())
}
