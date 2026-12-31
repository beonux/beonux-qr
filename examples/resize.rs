// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Resize QR codes for different media: icons, social, print.
//!
//! Demonstrates producing multiple sizes from a single QR code
//! for responsive design across digital and physical media.
//!
//! Run: `cargo run --example resize`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "support.rs"]
mod support;

use qrc::QRCode;

fn main() {
    support::header("qrc -- resize");

    let qr = QRCode::from_string("https://example.com".to_string());

    thumbnail(&qr);
    social_media(&qr);
    print(&qr);
    banner(&qr);
    with_the_macro(&qr);

    support::summary(5);
}

/// Thumbnail (favicon / app icon).
fn thumbnail(qr: &QRCode) {
    support::task_with_output("Thumbnail for app icons (64x64)", || {
        let img = qr.resized(64, 64);
        let (w, h) = img.dimensions();
        vec![
            format!("Dimensions: {}x{} px", w, h),
            format!("Pixels:     {}", w as usize * h as usize),
            "Use case:   Favicon, notification badge".to_string(),
        ]
    });
}

/// Social media (Instagram, Twitter).
fn social_media(qr: &QRCode) {
    support::task_with_output("Social media post (512x512)", || {
        let img = qr.resized(512, 512);
        let (w, h) = img.dimensions();
        vec![
            format!("Dimensions: {}x{} px", w, h),
            "Use case:   Instagram story, Twitter post".to_string(),
        ]
    });
}

/// Print (300 DPI, ~4 inches).
fn print(qr: &QRCode) {
    support::task_with_output("Print-ready (1200x1200 for 300 DPI)", || {
        let img = qr.resized(1200, 1200);
        let (w, h) = img.dimensions();
        vec![
            format!("Dimensions: {}x{} px", w, h),
            format!(
                "At 300 DPI: {:.1}x{:.1} inches",
                f64::from(w) / 300.0,
                f64::from(h) / 300.0
            ),
            "Use case:   Flyers, posters, packaging".to_string(),
        ]
    });
}

/// Non-square (banner style).
fn banner(qr: &QRCode) {
    support::task_with_output("Banner aspect ratio (800x400)", || {
        let img = qr.resized(800, 400);
        let (w, h) = img.dimensions();
        vec![
            format!("Dimensions: {}x{} px", w, h),
            format!("Ratio:      {}:{}", w / 400, h / 400),
            "Use case:   Email banner, horizontal placement".to_string(),
        ]
    });
}

/// Using the resize! macro.
fn with_the_macro(qr: &QRCode) {
    support::task_with_output("Square resize via resize! macro (256x256)", || {
        let img = qrc::resize!(qr, 256);
        let (w, h) = img.dimensions();
        vec![
            format!("Dimensions: {}x{} px", w, h),
            "Macro:      resize!(qr, 256)".to_string(),
        ]
    });
}
