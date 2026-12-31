// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Branded business-card QR: a vCard contact code with a logo centred in a
//! clean white knockout — the kind of code you put on a business card.
//!
//! Scannability is preserved by construction:
//!   * highest error correction (`EcLevel::H`, ~30% recovery) absorbs the logo,
//!   * a 4-module quiet zone is added (the raster renderer omits it), and
//!   * the knockout stays small (~8% of the code area).
//!
//! Run with your own logo (PNG/JPG/GIF):
//!   cargo run --example business_card -- path/to/logo.png
//! …or with no argument to use a placeholder mark.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{imageops, ImageBuffer, Rgba, RgbaImage};
use qrc::payload::vcard::BusinessCard;
use qrc::{EcLevel, QRCode};

const MODULE_PX: u32 = 12; // pixels per QR module
const QUIET_MODULES: u32 = 4; // mandatory quiet-zone width
const INK: Rgba<u8> = Rgba([0x1d, 0x1d, 0x1f, 255]); // brand ink for the placeholder
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1 — The contact card. Scanners offer "Add to Contacts" for a vCard.
    let card = BusinessCard::new("Jane Doe")
        .organization("Acme, Inc.")
        .title("Principal Engineer")
        .email("jane@acme.example")
        .url("https://acme.example");

    // 2 and 3 — The code on white, with its quiet zone.
    let mut img = code_on_white(card.to_vcard())?;

    // 4 — White circular knockout at the centre.
    let radius = (img.width() as f32 * 0.16) as i32;
    knock_out(&mut img, radius);

    // 5 — The logo: a real file if supplied, else a placeholder ring.
    let logo = match std::env::args().nth(1) {
        Some(path) => image::open(path)?.to_rgba8(),
        None => placeholder_logo(),
    };
    put_logo(&mut img, &logo, radius);

    img.save("business_card.png")?;
    let side = img.width();
    println!("Wrote business_card.png ({side}x{side}) — scan to add Jane Doe to your contacts.");
    Ok(())
}

/// The code of a text, with a 4-module quiet zone around it.
fn code_on_white(text: String) -> Result<RgbaImage, Box<dyn std::error::Error>> {
    // The highest error-correction level, so the centred logo doesn't push the
    // code below the decode threshold.
    let qr = QRCode::from_string(text).with_ec_level(EcLevel::H);
    let modules = qr.try_to_qrcode()?.width() as u32; // QR side, in modules
    let core = qr.to_png(modules * MODULE_PX); // crisp, but no quiet zone

    let quiet = QUIET_MODULES * MODULE_PX;
    let dim = modules * MODULE_PX + 2 * quiet;
    let mut img: RgbaImage = ImageBuffer::from_pixel(dim, dim, WHITE);
    imageops::overlay(&mut img, &core, quiet.into(), quiet.into());
    Ok(img)
}

/// Clear a circle in the middle.
fn knock_out(img: &mut RgbaImage, radius: i32) {
    let middle = img.width() as i32 / 2;
    for y in -radius..radius {
        for x in -radius..radius {
            if x * x + y * y <= radius * radius {
                img.put_pixel((middle + x) as u32, (middle + y) as u32, WHITE);
            }
        }
    }
}

/// Put the logo into the circle, at ~80% of its size. Points that are almost
/// transparent are left out.
fn put_logo(img: &mut RgbaImage, logo: &RgbaImage, radius: i32) {
    let side = (2.0 * radius as f32 * 0.8) as u32;
    let logo = imageops::resize(logo, side, side, imageops::FilterType::Lanczos3);
    let corner = img.width() / 2 - side / 2;
    for (x, y, point) in logo.enumerate_pixels() {
        if point[3] > 40 {
            img.put_pixel(corner + x, corner + y, *point);
        }
    }
}

/// A simple brand mark (a coloured ring) used when no logo file is supplied.
fn placeholder_logo() -> RgbaImage {
    let size: u32 = 256;
    let c = size as i32 / 2;
    let outer = (size as f32 * 0.46) as i32;
    let inner = (size as f32 * 0.30) as i32;
    ImageBuffer::from_fn(size, size, |x, y| {
        let (dx, dy) = (x as i32 - c, y as i32 - c);
        let d2 = dx * dx + dy * dy;
        if d2 <= outer * outer && d2 >= inner * inner {
            INK
        } else {
            Rgba([0, 0, 0, 0]) // transparent
        }
    })
}
