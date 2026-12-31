// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Draws one code in every figure and in every palette, as SVG files in the
//! temporary folder.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::design::{Design, Eyes, Outline, Palette};
use qrc::{ModuleShape, QRCode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join("qrc-gallery");
    std::fs::create_dir_all(&folder)?;
    let code = QRCode::from_string("https://example.com".to_string())
        .with_shape(ModuleShape::RoundedSquare);

    let mut designs = Vec::new();
    for (name, outline) in Outline::ALL {
        let design = Design {
            outline,
            ..Design::default()
        };
        designs.push((format!("outline-{name}"), design));
    }
    for name in Palette::names() {
        let design = Design {
            palette: Palette::named(name).ok_or("no such palette")?,
            eyes: Eyes::Rounded,
            caption: name.replace('-', " "),
            ..Design::default()
        };
        designs.push((format!("palette-{name}"), design));
    }
    for (name, design) in &designs {
        let file = folder.join(format!("{name}.svg"));
        std::fs::write(file, code.designed(design)?.to_svg(600))?;
    }
    println!("{} pictures in {}", designs.len(), folder.display());
    Ok(())
}
