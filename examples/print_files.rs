// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Files for a printer, measured in millimetres: PDF and EPS hold shapes and
//! not pixels, and a PNG has the pixels that the printer needs.
//!
//! Run: `cargo run --example print_files`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::design::Design;
use qrc::{EcLevel, QRCode};

/// The width of the label on paper.
const MILLIMETRES: f64 = 30.0;
/// Pixels to the inch.
const PRINTER: f64 = 300.0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join("qrc-print-files");
    std::fs::create_dir_all(&folder)?;
    let code =
        QRCode::from_string("https://example.com/box/7".to_string()).with_ec_level(EcLevel::Q);
    let label = code.designed(&Design::default())?;

    // Below a third of a millimetre many phones give up.
    let module = MILLIMETRES / label.modules_wide();
    println!("{MILLIMETRES} mm wide, one module is {module:.2} mm");

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // below 1000
    let pixels = (MILLIMETRES / 25.4 * PRINTER).ceil() as u32;
    println!("as a PNG {pixels} x {} pixels", label.height_for(pixels));
    let picture = label.to_image(pixels);
    assert_eq!(picture.height(), label.height_for(pixels));

    for (name, file) in [
        ("label.pdf", label.to_pdf(MILLIMETRES)?),
        ("label.eps", label.to_eps(MILLIMETRES)?),
        ("label.png", label.to_png_bytes(pixels)?),
        ("label.jpg", code.to_jpg_with_quality(pixels, 95)?),
    ] {
        std::fs::write(folder.join(name), &file)?;
        println!("{name}: {} bytes", file.len());
    }
    println!("{}", folder.display());
    Ok(())
}
