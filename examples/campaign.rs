// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Codes for posters: each says what happens when it is scanned.
//!
//! The address is one of your own that forwards the visitor. It can point
//! somewhere else next week, and the printed code stays right.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::design::{Design, Outline, Palette};
use qrc::{EcLevel, ModuleShape, QRCode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join("qrc-campaign");
    std::fs::create_dir_all(&folder)?;
    for (name, address, caption, outline, palette) in [
        (
            "app",
            "https://go.example.com/app",
            "Get the app",
            Outline::Bubble,
            "macos-blue",
        ),
        (
            "try-on",
            "https://go.example.com/try-on",
            "Try it on",
            Outline::Circle,
            "macos-purple",
        ),
        (
            "playlist",
            "https://go.example.com/list",
            "Scan to play",
            Outline::Heart,
            "macos-pink",
        ),
        (
            "sale",
            "https://go.example.com/sale",
            "Scan for 15% off",
            Outline::Shield,
            "macos-orange",
        ),
        (
            "beonux",
            "https://beonux.com",
            "Meet Beonux",
            Outline::Beonux,
            "beonux-porcelain",
        ),
    ] {
        let design = Design {
            palette: Palette::named(palette).ok_or("no such palette")?,
            outline,
            caption: caption.to_string(),
            ..Design::default()
        };
        // A poster gets scratched and rained on.
        let code = QRCode::from_string(address.to_string())
            .with_ec_level(EcLevel::Q)
            .with_shape(ModuleShape::RoundedSquare);
        let file = folder.join(format!("{name}.svg"));
        std::fs::write(&file, code.designed(&design)?.to_svg(1200))?;
        println!("{}", file.display());
    }
    Ok(())
}
