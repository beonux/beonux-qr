// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! EMVCo Merchant-Presented Mode (MPM) payment payloads.
//!
//! Builds the TLV-encoded, CRC-checked string defined by the
//! [EMVCo QR Code Specification for Payment Systems (MPM)][emvco] that banking
//! apps scan to pay a merchant. A value that its field cannot hold is an
//! [`EmvcoError`]: written all the same, it would reach into the next field.
//!
//! ```
//! use qrc::payload::emvco::{MerchantAccount, MerchantPayment};
//! use qrc::QRCode;
//!
//! let account = MerchantAccount::new(26, "com.example.pay").merchant_id("12345678");
//! let payment = MerchantPayment::new(account, "840", "US", "Acme Coffee", "Springfield")
//!     .amount("4.50");
//! let qr = QRCode::from_string(payment.to_emvco()?);
//! assert!(qr.try_to_qrcode().is_ok());
//! # Ok::<(), qrc::payload::emvco::EmvcoError>(())
//! ```
//!
//! [emvco]: https://www.emvco.com/emv-technologies/qrcodes/

/// CRC-16/CCITT-FALSE (poly `0x1021`, init `0xFFFF`) over `data`, as required by
/// EMVCo tag 63.
fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// A value that does not fit the field it was given for.
///
/// It names the field and what the field takes, never the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmvcoError {
    /// The field, as the functions of this module name it.
    field: &'static str,
    /// What the field takes.
    takes: Takes,
}

impl EmvcoError {
    /// The field with the wrong value, for example `merchant name`.
    #[must_use]
    pub fn field(&self) -> &'static str {
        self.field
    }
}

impl core::fmt::Display for EmvcoError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let field = self.field;
        match self.takes {
            Takes::Text(most) => {
                write!(
                    f,
                    "{field}: 1 to {most} printable ASCII characters are needed"
                )
            }
            Takes::Digits(count) => write!(f, "{field}: {count} digits are needed"),
            Takes::Letters(count) => write!(f, "{field}: {count} capital letters are needed"),
            Takes::Amount => write!(
                f,
                "{field}: an amount over zero is needed, up to 13 digits with a point for the decimals"
            ),
        }
    }
}

impl std::error::Error for EmvcoError {}

/// What a field takes. No length is over 99, the most that two digits hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Takes {
    /// One to so many printable ASCII characters.
    Text(usize),
    /// Exactly so many digits.
    Digits(usize),
    /// Exactly so many capital letters.
    Letters(usize),
    /// Digits with at most one point, 13 characters at most, and not zero.
    Amount,
}

impl Takes {
    /// Whether the field takes `value`.
    fn fits(self, value: &str) -> bool {
        let every = |allowed: fn(&u8) -> bool| value.as_bytes().iter().all(allowed);
        match self {
            Takes::Text(most) => value.len() <= most && is_text(value),
            Takes::Digits(count) => value.len() == count && every(u8::is_ascii_digit),
            Takes::Letters(count) => value.len() == count && every(u8::is_ascii_uppercase),
            Takes::Amount => value.len() <= 13 && is_amount(value),
        }
    }
}

/// Something, and all of it printable ASCII.
fn is_text(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| (b' '..=b'~').contains(&b))
}

/// Digits with at most one point between or behind them, and more than zero.
fn is_amount(value: &str) -> bool {
    let (whole, decimals) = value.split_once('.').unwrap_or((value, ""));
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    let zero = value.bytes().all(|b| matches!(b, b'0' | b'.'));
    !whole.is_empty() && digits(whole) && digits(decimals) && !zero
}

/// Encodes one EMVCo data object as `ID || LEN || VALUE` (two-digit length).
/// The value is known to be shorter than 100 bytes.
fn tlv(id: &str, value: &str) -> String {
    format!("{id}{:02}{value}", value.len())
}

/// [`tlv`] of a value from outside, if the field takes it.
fn checked(id: &str, field: &'static str, takes: Takes, value: &str) -> Result<String, EmvcoError> {
    if takes.fits(value) {
        Ok(tlv(id, value))
    } else {
        Err(EmvcoError { field, takes })
    }
}

/// A merchant account information object (tags 26–51): a globally-unique
/// identifier plus an optional scheme-specific merchant id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MerchantAccount {
    /// Tag in the 26–51 range that identifies the payment scheme.
    tag: u8,
    /// Globally unique identifier (sub-tag 00), e.g. a reverse-DNS string.
    guid: String,
    /// Scheme-specific merchant identifier (sub-tag 01).
    merchant_id: Option<String>,
}

impl MerchantAccount {
    /// Creates account information under `tag` (clamped to 26–51) with the given
    /// globally-unique identifier.
    #[must_use]
    pub fn new(tag: u8, guid: impl Into<String>) -> Self {
        MerchantAccount {
            tag: tag.clamp(26, 51),
            guid: guid.into(),
            merchant_id: None,
        }
    }

    /// Sets the scheme-specific merchant id (sub-tag 01).
    #[must_use]
    pub fn merchant_id(mut self, id: impl Into<String>) -> Self {
        self.merchant_id = Some(id.into());
        self
    }

    /// Serialises to the outer `tag || len || (sub-TLVs)` object.
    fn to_tlv(&self) -> Result<String, EmvcoError> {
        let mut inner = checked("00", "account identifier", Takes::Text(32), &self.guid)?;
        if let Some(id) = &self.merchant_id {
            // What the two objects and their lengths leave of 99 characters.
            let left = Takes::Text(95 - inner.len());
            inner.push_str(&checked("01", "merchant id", left, id)?);
        }
        Ok(tlv(&format!("{:02}", self.tag), &inner))
    }
}

/// An EMVCo merchant-presented payment that serialises to the text of a code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MerchantPayment {
    /// Merchant account information (tags 26–51).
    account: MerchantAccount,
    /// Merchant Category Code (tag 52).
    category_code: String,
    /// Transaction currency, ISO 4217 numeric (tag 53), e.g. `840` for USD.
    currency: String,
    /// Transaction amount (tag 54); when present the code is dynamic.
    amount: Option<String>,
    /// Country code, ISO 3166-1 alpha-2 (tag 58).
    country_code: String,
    /// Merchant name (tag 59).
    merchant_name: String,
    /// Merchant city (tag 60).
    merchant_city: String,
}

impl MerchantPayment {
    /// Creates a static payment with the required fields. `currency` is the
    /// ISO 4217 numeric code and `country_code` the ISO 3166-1 alpha-2 code.
    #[must_use]
    pub fn new(
        account: MerchantAccount,
        currency: impl Into<String>,
        country_code: impl Into<String>,
        merchant_name: impl Into<String>,
        merchant_city: impl Into<String>,
    ) -> Self {
        MerchantPayment {
            account,
            category_code: "0000".to_string(),
            currency: currency.into(),
            amount: None,
            country_code: country_code.into(),
            merchant_name: merchant_name.into(),
            merchant_city: merchant_city.into(),
        }
    }

    /// Sets the Merchant Category Code (tag 52).
    #[must_use]
    pub fn category_code(mut self, mcc: impl Into<String>) -> Self {
        self.category_code = mcc.into();
        self
    }

    /// Sets the transaction amount (tag 54), making the code dynamic.
    #[must_use]
    pub fn amount(mut self, amount: impl Into<String>) -> Self {
        self.amount = Some(amount.into());
        self
    }

    /// Serialises to the full EMVCo MPM payload, including the trailing CRC.
    ///
    /// # Errors
    ///
    /// Returns an [`EmvcoError`] that names the first field whose value the
    /// specification does not allow: too long, empty, or not in its alphabet.
    pub fn to_emvco(&self) -> Result<String, EmvcoError> {
        let mut s = tlv("00", "01"); // payload format indicator
        s.push_str(&tlv("01", if self.amount.is_some() { "12" } else { "11" })); // dynamic or static
        s.push_str(&self.account.to_tlv()?);
        for (id, field, takes, value) in [
            (
                "52",
                "category code",
                Takes::Digits(4),
                Some(&self.category_code),
            ),
            ("53", "currency", Takes::Digits(3), Some(&self.currency)),
            ("54", "amount", Takes::Amount, self.amount.as_ref()),
            (
                "58",
                "country code",
                Takes::Letters(2),
                Some(&self.country_code),
            ),
            (
                "59",
                "merchant name",
                Takes::Text(25),
                Some(&self.merchant_name),
            ),
            (
                "60",
                "merchant city",
                Takes::Text(15),
                Some(&self.merchant_city),
            ),
        ] {
            if let Some(value) = value {
                s.push_str(&checked(id, field, takes, value)?);
            }
        }
        // CRC is computed over everything including the tag+length "6304".
        s.push_str("6304");
        s.push_str(&format!("{:04X}", crc16(s.as_bytes())));
        Ok(s)
    }
}
