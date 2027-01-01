// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A transfer in euro that a banking app fills in (EPC069-12, version 3.0),
//! also known as GiroCode.
//!
//! Every field is checked before it is written. The guideline asks that the
//! same data also stands beside the code as plain text, so that the payer can
//! compare it.
//!
//! ```
//! use qrc::payload::sepa::SepaPayment;
//!
//! let payment = SepaPayment::new("Franz Mustermänn", "DE71 1102 2033 0123 4567 89")
//!     .amount("12.30")
//!     .text("Invoice 2027-001");
//! let svg = payment.to_code()?.to_svg(512);
//! assert!(svg.starts_with("<svg"));
//! # Ok::<(), qrc::payload::sepa::SepaError>(())
//! ```

use crate::{EcLevel, QRCode};

/// A field that cannot be written as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SepaError {
    /// The name of the field.
    field: &'static str,
    /// What it takes.
    takes: &'static str,
}

impl SepaError {
    /// The field that is wrong, by the name of its method.
    #[must_use]
    pub fn field(&self) -> &'static str {
        self.field
    }
}

impl core::fmt::Display for SepaError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: {}", self.field, self.takes)
    }
}

impl std::error::Error for SepaError {}

/// The most bytes of a payment, and the largest version of its code.
const MOST: usize = 331;
const LARGEST: u8 = 13;

/// A SEPA credit transfer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SepaPayment {
    name: String,
    iban: String,
    bic: String,
    amount: String,
    purpose: String,
    reference: String,
    text: String,
    note: String,
}

/// Whether the two check digits of an IBAN or of a creditor reference are
/// right (ISO 7064, MOD 97-10): the first four characters go to the end, a
/// letter counts as two digits, and 1 is left after division by 97.
fn is_checked(text: &str) -> bool {
    let (head, tail) = text.split_at(4);
    let rest = tail.chars().chain(head.chars()).try_fold(0, |rest, c| {
        let value = c.to_digit(36)?;
        let shift = if value < 10 { 10 } else { 100 };
        Some((rest * shift + value) % 97)
    });
    rest == Some(1)
}

/// Two capitals, two digits that fit the rest, and then 11 to 30 more.
fn is_iban(iban: &str) -> bool {
    let bytes = iban.as_bytes();
    let plain = |b: &u8| b.is_ascii_uppercase() || b.is_ascii_digit();
    (15..=34).contains(&bytes.len())
        && bytes.iter().all(plain)
        && bytes[..2].iter().all(u8::is_ascii_uppercase)
        && bytes[2..4].iter().all(u8::is_ascii_digit)
        // 00, 01 and 99 would pass for 97, 98 and 02.
        && !["00", "01", "99"].contains(&&iban[2..4])
        && is_checked(iban)
}

/// Four letters for the bank, two for the country, two and perhaps three more.
fn is_bic(bic: &str) -> bool {
    let plain = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit();
    [8, 11].contains(&bic.len())
        && bic.bytes().all(plain)
        && bic.as_bytes()[4..6].iter().all(u8::is_ascii_uppercase)
}

/// 0.01 to 999999999.99, with a point and no sign.
fn is_amount(amount: &str) -> bool {
    let (euros, cents) = amount.split_once('.').unwrap_or((amount, "0"));
    let digits = |text: &str, most| {
        (1..=most).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())
    };
    digits(euros, 9) && digits(cents, 2) && amount.bytes().any(|b| (b'1'..=b'9').contains(&b))
}

/// A creditor reference that says it has check digits has the right ones.
fn is_reference(reference: &str) -> bool {
    let checked = |b: &[u8]| b.starts_with(b"RF") && b[2..4].iter().all(u8::is_ascii_digit);
    let says_so = reference.len() > 4 && reference.is_ascii() && checked(reference.as_bytes());
    is_line(reference, 35) && (!says_so || is_checked(reference))
}

fn is_name(name: &str) -> bool {
    !name.trim().is_empty() && is_line(name, 70)
}

fn is_purpose(purpose: &str) -> bool {
    purpose.len() <= 4 && purpose.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// A field that may be missing.
fn or_empty(text: &str, right: fn(&str) -> bool) -> bool {
    text.is_empty() || right(text)
}

/// Up to `most` characters of text: a line break would begin the next field.
fn is_line(text: &str, most: usize) -> bool {
    text.chars().count() <= most && !text.chars().any(char::is_control)
}

impl SepaPayment {
    /// A transfer to the account `iban` of `name`. The IBAN may have spaces.
    #[must_use]
    pub fn new(name: impl Into<String>, iban: &str) -> Self {
        SepaPayment {
            name: name.into(),
            iban: iban.replace(' ', "").to_ascii_uppercase(),
            ..Default::default()
        }
    }

    /// Sets the BIC of the bank. Only payments to countries outside the
    /// European Economic Area need it.
    #[must_use]
    pub fn bic(mut self, bic: &str) -> Self {
        self.bic = bic.replace(' ', "").to_ascii_uppercase();
        self
    }

    /// Sets the amount in euro, such as `12.30`. Without it the payer fills it
    /// in.
    #[must_use]
    pub fn amount(mut self, amount: impl Into<String>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Sets the purpose, a code of up to four characters such as `GDDS`.
    #[must_use]
    pub fn purpose(mut self, purpose: impl Into<String>) -> Self {
        self.purpose = purpose.into();
        self
    }

    /// Sets the structured reference, such as `RF18539007547034`. A payment
    /// has this or a [`text`](Self::text), not both.
    #[must_use]
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = reference.into();
        self
    }

    /// Sets the text for the one who is paid, up to 140 characters.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// Sets a note for the payer, up to 70 characters.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    /// Each field: its name, whether it is right, and what it takes.
    fn fields(&self) -> [(&'static str, bool, &'static str); 8] {
        let one = self.reference.is_empty() || self.text.is_empty();
        [
            (
                "name",
                is_name(&self.name),
                "1 to 70 characters in one line",
            ),
            (
                "iban",
                is_iban(&self.iban),
                "an account number whose check digits are right",
            ),
            ("bic", or_empty(&self.bic, is_bic), "8 or 11 characters"),
            (
                "amount",
                or_empty(&self.amount, is_amount),
                "0.01 to 999999999.99, with a point",
            ),
            (
                "purpose",
                is_purpose(&self.purpose),
                "up to 4 letters or digits",
            ),
            (
                "reference",
                is_reference(&self.reference),
                "up to 35 characters in one line, and right check digits after RF",
            ),
            (
                "text",
                one && is_line(&self.text, 140),
                "up to 140 characters in one line, and no reference beside it",
            ),
            (
                "note",
                is_line(&self.note, 70),
                "up to 70 characters in one line",
            ),
        ]
    }

    fn check(&self) -> Result<(), SepaError> {
        let wrong = self.fields().into_iter().find(|(_, right, _)| !right);
        wrong.map_or(Ok(()), |(field, _, takes)| Err(SepaError { field, takes }))
    }

    /// The payment as text for a code, in UTF-8.
    ///
    /// # Errors
    ///
    /// Returns a [`SepaError`] that names the first field that is wrong.
    pub fn to_text(&self) -> Result<String, SepaError> {
        self.check()?;
        // Version 1 needs a BIC, and every app that reads version 2 knows it.
        let version = if self.bic.is_empty() { "002" } else { "001" };
        let euros = match self.amount.as_str() {
            "" => String::new(),
            amount => format!("EUR{amount}"),
        };
        let lines = [
            "BCD",
            version,
            "1",
            "SCT",
            &self.bic,
            &self.name,
            &self.iban,
            &euros,
            &self.purpose,
            &self.reference,
            &self.text,
            &self.note,
        ];
        let text = lines.join("\n");
        // Nothing follows the last field that has something in it.
        let text = text.trim_end_matches('\n');
        if text.len() > MOST {
            return Err(TOO_LONG);
        }
        Ok(text.to_string())
    }

    /// The code of the payment, as the guideline asks for it: level M, and
    /// version 13 at most.
    ///
    /// # Errors
    ///
    /// Returns a [`SepaError`] that names the first field that is wrong, or
    /// `payment` when all of them together are too long.
    pub fn to_code(&self) -> Result<QRCode, SepaError> {
        let code = QRCode::from_string(self.to_text()?).with_ec_level(EcLevel::M);
        match code.try_to_qrcode() {
            Ok(modules) if modules.version() <= LARGEST => Ok(code),
            _ => Err(TOO_LONG),
        }
    }
}

const TOO_LONG: SepaError = SepaError {
    field: "payment",
    takes: "331 bytes at most, all fields together",
};
