// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Export QR codes in every supported image format.
//!
//! Generates PNG, JPG, GIF, and SVG files for a real-world URL,
//! showing file sizes and dimensions for each format.
//!
//! Run: `cargo run --example formats`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "support.rs"]
mod support;

use qrc::QRCode;
use std::fs;
use std::path::Path;

/// Points on each side.
const SIZE: u32 = 512;

fn main() {
    support::header("qrc -- formats");

    let url = "https://docs.rs/qrc";
    let qr = QRCode::from_string(url.to_string());

    support::with_temp_dir("formats", |dir| {
        png(&qr, dir);
        jpg(&qr, dir);
        gif(&qr, dir);
        svg(&qr, dir);
    });

    support::summary(4);
}

/// PNG output.
fn png(qr: &QRCode, dir: &Path) {
    support::task_with_output("Export as PNG (lossless, web-ready)", || {
        let img = qr.to_png(SIZE);
        let path = dir.join("qrcode.png");
        img.save(&path).unwrap();
        let file_size = fs::metadata(&path).unwrap().len();
        vec![
            format!("Dimensions: {}x{} px", SIZE, SIZE),
            format!("File size:  {} bytes", file_size),
            format!("Path:       {}", path.display()),
        ]
    });
}

/// JPG output.
fn jpg(qr: &QRCode, dir: &Path) {
    support::task_with_output("Export as JPG (compressed, print-ready)", || {
        let jpg_bytes = qr.to_jpg(SIZE).unwrap();
        let path = dir.join("qrcode.jpg");
        fs::write(&path, &jpg_bytes).unwrap();
        vec![
            format!("Dimensions: {}x{} px", SIZE, SIZE),
            format!("File size:  {} bytes", jpg_bytes.len()),
            "Use case:   Print materials, email attachments".to_string(),
        ]
    });
}

/// GIF output.
fn gif(qr: &QRCode, dir: &Path) {
    support::task_with_output("Export as GIF (small palette, universal)", || {
        let gif_bytes = qr.to_gif(SIZE).unwrap();
        let path = dir.join("qrcode.gif");
        fs::write(&path, &gif_bytes).unwrap();
        vec![
            format!("Dimensions: {}x{} px", SIZE, SIZE),
            format!("File size:  {} bytes", gif_bytes.len()),
            "Use case:   Legacy systems, email signatures".to_string(),
        ]
    });
}

/// SVG output.
fn svg(qr: &QRCode, dir: &Path) {
    support::task_with_output("Export as SVG (vector, infinite scaling)", || {
        let svg = qr.to_svg(SIZE);
        let path = dir.join("qrcode.svg");
        fs::write(&path, &svg).unwrap();
        let file_size = fs::metadata(&path).unwrap().len();
        vec![
            format!("SVG length: {} chars", svg.len()),
            format!("File size:  {} bytes", file_size),
            "Use case:   Logos, responsive web, high-DPI print".to_string(),
        ]
    });
}
