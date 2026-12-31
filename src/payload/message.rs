// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Letters, text messages, calls and places: what a phone opens by itself.
//!
//! ```
//! use qrc::payload::message;
//!
//! assert_eq!(
//!     message::email("shop@example.com", "Order 7", "Is it ready?"),
//!     "mailto:shop@example.com?subject=Order%207&body=Is%20it%20ready%3F"
//! );
//! assert_eq!(message::sms("+44 1632 960000", "JOIN"), "SMSTO:+441632960000:JOIN");
//! assert_eq!(message::call("+44 1632 960000"), "tel:+441632960000");
//! assert_eq!(message::place(51.5007, -0.1246).as_deref(), Some("geo:51.500700,-0.124600"));
//! ```

use super::percent;

/// The digits of a telephone number, and a plus sign in front.
fn number(text: &str) -> String {
    let plus = if text.trim_start().starts_with('+') {
        "+"
    } else {
        ""
    };
    let digits = text.chars().filter(char::is_ascii_digit);
    plus.chars().chain(digits).collect()
}

/// A letter to `to`, with a subject and a text; empty ones are left out
/// (RFC 6068).
#[must_use]
pub fn email(to: &str, subject: &str, body: &str) -> String {
    let fields = [("subject", subject), ("body", body)];
    let fields: Vec<String> = fields
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("{name}={}", percent(value)))
        .collect();
    let to = percent(to).replace("%40", "@");
    let mark = if fields.is_empty() { "" } else { "?" };
    format!("mailto:{to}{mark}{}", fields.join("&"))
}

/// A text message to a number, written and not yet sent.
#[must_use]
pub fn sms(to: &str, text: &str) -> String {
    format!("SMSTO:{}:{text}", number(to))
}

/// A call to a number (RFC 3966). The phone asks before it calls.
#[must_use]
pub fn call(to: &str) -> String {
    format!("tel:{}", number(to))
}

/// A place on the map (RFC 5870), or `None` when there is no such place.
#[must_use]
pub fn place(latitude: f64, longitude: f64) -> Option<String> {
    let real = latitude.abs() <= 90.0 && longitude.abs() <= 180.0;
    real.then(|| format!("geo:{latitude:.6},{longitude:.6}"))
}
