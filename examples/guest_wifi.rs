// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A sign for a table: guests scan it and are on the network, without
//! typing a password.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::design::{Design, Eyes, Outline, Palette};
use qrc::payload::wifi::{WifiNetwork, WifiSecurity};
use qrc::QRCode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let network = WifiNetwork::new("Guests")
        .security(WifiSecurity::Wpa)
        .password("correct horse");
    let design = Design {
        palette: Palette::named("beonux-porcelain").ok_or("no such palette")?,
        outline: Outline::Hexagon,
        eyes: Eyes::Rounded,
        caption: "Free Wi-Fi".to_string(),
    };
    let file = std::env::temp_dir().join("qrc-guest-wifi.png");
    let code = QRCode::from_string(network.to_qr_string());
    std::fs::write(&file, code.designed(&design)?.to_png_bytes(1200)?)?;
    println!("{}", file.display());
    Ok(())
}
