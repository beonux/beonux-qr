// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Structured payload builders.
//!
//! These turn structured data into the exact text conventions that QR scanners
//! recognise (contacts, etc.), so the decoded code triggers a rich action
//! rather than showing raw text. They are plain string builders with no extra
//! dependencies.

pub mod emvco;
pub mod event;
pub mod link;
pub mod mecard;
pub mod message;
pub mod otp;
pub mod sepa;
pub mod vcard;
pub mod wifi;

pub use emvco::{EmvcoError, MerchantAccount, MerchantPayment};
pub use event::Event;
pub use link::ProductLink;
pub use mecard::MeCard;
pub use otp::{OneTimePassword, OtpAlgorithm, OtpError};
pub use sepa::{SepaError, SepaPayment};
pub use vcard::BusinessCard;
pub use wifi::{WifiNetwork, WifiSecurity};

/// `text` for a part of an address: all but letters, digits and `-._~` as
/// `%XX` (RFC 3986).
fn percent(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
