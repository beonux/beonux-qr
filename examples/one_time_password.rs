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
    let usual = OneTimePassword::new("Example", "ada@example.com", SECRET);
    println!("{}", usual.to_uri()?);
    println!("{}", QRCode::from_string(usual.to_uri()?).to_terminal());

    // Only for apps that you know: many take the usual values all the same.
    let longer = OneTimePassword::new("Example", "ada@example.com", SECRET)
        .algorithm(OtpAlgorithm::Sha256)
        .digits(8)
        .period(60);
    println!("{}", longer.to_uri()?);

    // By count in place of time.
    let counted = OneTimePassword::new("Example", "ada@example.com", SECRET).counter(0);
    println!("{}", counted.to_uri()?);

    let typo = OneTimePassword::new("Example", "ada@example.com", "0189");
    println!("A mistyped secret: {}", typo.to_uri().unwrap_err());
    Ok(())
}
