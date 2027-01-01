// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Codes that add an account to an authenticator app. Draw such a code, show
//! it once, and keep it nowhere: it holds the secret.
//!
//! Run: `cargo run --example one_time_password`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::payload::{OneTimePassword, OtpAlgorithm, OtpError};
use qrc::QRCode;

/// The secret of the tests in RFC 4226, which everybody knows.
const SECRET: &str = "GEZD GNBV GY3T QOJQ GEZD GNBV GY3T QOJQ";

fn main() -> Result<(), OtpError> {
    // Show the picture, and never print the link: a terminal keeps what it shows.
    let usual = OneTimePassword::new("Example", "ada@example.com", SECRET);
    let picture = QRCode::from_string(usual.to_uri()?).to_svg(256);
    assert!(picture.starts_with("<svg"));

    // Only for apps that you know: many take the usual values all the same.
    let longer = OneTimePassword::new("Example", "ada@example.com", SECRET)
        .algorithm(OtpAlgorithm::Sha256)
        .digits(8)
        .period(60);
    assert!(longer
        .to_uri()?
        .contains("&algorithm=SHA256&digits=8&period=60"));

    // By count in place of time.
    let counted = OneTimePassword::new("Example", "ada@example.com", SECRET).counter(0);
    assert!(counted.to_uri()?.ends_with("&counter=0"));
    println!("Three accounts are ready, and their secrets were not printed.");

    let typo = OneTimePassword::new("Example", "ada@example.com", "0189");
    println!("A mistyped secret: {}", typo.to_uri().unwrap_err());
    Ok(())
}
