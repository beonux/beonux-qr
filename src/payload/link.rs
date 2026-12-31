// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! GS1 Digital Link: one code for the till and for the shopper.
//!
//! [`ProductLink`] writes the number of a product, and if wanted its batch,
//! serial number and last day, into a web address of your own, as the
//! [GS1 Digital Link standard](https://ref.gs1.org/standards/digital-link/)
//! lays down. A till reads the numbers from the address; a phone opens it, and
//! your server decides what the shopper sees: origin, allergens, a product
//! passport, a waiting list.
//!
//! ```
//! use qrc::payload::link::ProductLink;
//!
//! let link = ProductLink::new("https://id.example.com", "9506000134352")
//!     .batch("ABC123")
//!     .expires("271231");
//! assert_eq!(
//!     link.to_link()?,
//!     "https://id.example.com/01/09506000134352/10/ABC123?17=271231"
//! );
//! # Ok::<(), qrc::payload::link::LinkError>(())
//! ```

use super::percent;

/// Which part of a [`ProductLink`] is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkError {
    /// The address does not begin with `https://` or `http://` and a name, or
    /// has a space, a `?` or a `#`.
    Address,
    /// The number is not a GTIN of 8, 12, 13 or 14 digits.
    Number,
    /// The last digit of the number does not match the others: a typing error.
    CheckDigit,
    /// The batch is empty, over 20 characters, or not of printable ASCII.
    Batch,
    /// The serial number is empty, over 20 characters, or not of printable ASCII.
    Serial,
    /// The last day is not `YYMMDD`.
    Day,
}

impl core::fmt::Display for LinkError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            LinkError::Address => "the address must begin with https:// and have no ? or #",
            LinkError::Number => "a product number has 8, 12, 13 or 14 digits",
            LinkError::CheckDigit => "the last digit of the product number does not match",
            LinkError::Batch => "a batch has 1 to 20 printable ASCII characters",
            LinkError::Serial => "a serial number has 1 to 20 printable ASCII characters",
            LinkError::Day => "the last day is written YYMMDD",
        })
    }
}

impl std::error::Error for LinkError {}

/// A product, as a GS1 Digital Link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductLink {
    address: String,
    number: String,
    batch: Option<String>,
    serial: Option<String>,
    expires: Option<String>,
}

/// Whether the last digit is the one that the others ask for: they count
/// three and one times in turn, from the right.
fn check_digit_is_right(digits: &[u8]) -> bool {
    let weights = [1, 3].into_iter().cycle();
    let sum: u32 = digits
        .iter()
        .rev()
        .zip(weights)
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    sum % 10 == 0
}

/// A day as `YYMMDD`. Day 00 stands for the end of the month.
fn is_day(text: &str) -> bool {
    let part = |from: usize| text[from..from + 2].parse::<u8>().unwrap_or(99);
    text.len() == 6
        && text.bytes().all(|b| b.is_ascii_digit())
        && (1..=12).contains(&part(2))
        && part(4) <= 31
}

fn is_code(text: &str) -> bool {
    (1..=20).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_graphic())
}

fn is_address(text: &str) -> bool {
    let name = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"));
    let plain = |b: u8| b.is_ascii_graphic() && !matches!(b, b'?' | b'#');
    name.is_some_and(|n| !n.is_empty() && !n.starts_with('/') && n.bytes().all(plain))
}

impl ProductLink {
    /// The product with this number (GTIN), at a web address of yours.
    #[must_use]
    pub fn new(address: impl Into<String>, number: impl Into<String>) -> Self {
        ProductLink {
            address: address.into(),
            number: number.into(),
            batch: None,
            serial: None,
            expires: None,
        }
    }

    /// Sets the batch or lot, key 10.
    #[must_use]
    pub fn batch(mut self, batch: impl Into<String>) -> Self {
        self.batch = Some(batch.into());
        self
    }

    /// Sets the serial number of this one piece, key 21.
    #[must_use]
    pub fn serial(mut self, serial: impl Into<String>) -> Self {
        self.serial = Some(serial.into());
        self
    }

    /// Sets the last day of use as `YYMMDD`, key 17.
    #[must_use]
    pub fn expires(mut self, day: impl Into<String>) -> Self {
        self.expires = Some(day.into());
        self
    }

    /// The number with 14 digits.
    fn gtin(&self) -> Result<String, LinkError> {
        let digits = self.number.as_bytes();
        if !matches!(digits.len(), 8 | 12 | 13 | 14) || !digits.iter().all(u8::is_ascii_digit) {
            return Err(LinkError::Number);
        }
        if !check_digit_is_right(digits) {
            return Err(LinkError::CheckDigit);
        }
        Ok(format!("{:0>14}", self.number))
    }

    /// The address for the code.
    ///
    /// # Errors
    ///
    /// Returns a [`LinkError`] that names the first part that is wrong. A
    /// mistyped product number is found by its check digit.
    pub fn to_link(&self) -> Result<String, LinkError> {
        if !is_address(&self.address) {
            return Err(LinkError::Address);
        }
        let mut link = format!("{}/01/{}", self.address.trim_end_matches('/'), self.gtin()?);
        for (key, value, error) in [
            ("10", &self.batch, LinkError::Batch),
            ("21", &self.serial, LinkError::Serial),
        ] {
            if let Some(value) = value {
                if !is_code(value) {
                    return Err(error);
                }
                link.push_str(&format!("/{key}/{}", percent(value)));
            }
        }
        if let Some(day) = &self.expires {
            if !is_day(day) {
                return Err(LinkError::Day);
            }
            link.push_str(&format!("?17={day}"));
        }
        Ok(link)
    }
}
