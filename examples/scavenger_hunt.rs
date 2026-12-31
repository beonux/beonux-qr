// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! One code for each hidden prize. Each has a serial number, so that your
//! server can accept it once.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::payload::ProductLink;
use qrc::QRCode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Take these from a random source of your own: numbers in a row are guessed.
    for serial in ["K7Q2M9XW", "3FJ8ZTRB", "V5N1CPHD"] {
        let link = ProductLink::new("https://hunt.example.com", "9506000134352")
            .serial(serial)
            .to_link()?;
        println!(
            "{link}\n{}",
            QRCode::from_string(link.clone()).to_terminal()
        );
    }
    Ok(())
}
