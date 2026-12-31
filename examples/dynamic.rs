// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A printed code whose destination can still change.
//!
//! A code itself never changes. Put an address of your own in it, and let
//! your server send people on from there.
//!
//! Run: `cargo run --example dynamic`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "support.rs"]
mod support;

use qrc::QRCode;

fn main() {
    support::header("qrc -- dynamic");

    support::task_with_output("A ticket printed weeks before the event", || {
        let qr = QRCode::from_string("https://example.com/t/8842".to_string());
        let code = qr.to_qrcode();
        vec![
            format!("In the code: {}", String::from_utf8_lossy(&qr.data)),
            format!("Modules:     {}x{}", code.width(), code.width()),
            "New venue?   Change where /t/8842 leads, not the ticket".to_string(),
        ]
    });

    support::summary(1);
}
