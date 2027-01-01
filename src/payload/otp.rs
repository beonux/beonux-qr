// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! An account for an authenticator app: an `otpauth://` address, as the key
//! address format of Google Authenticator describes it.
//!
//! The secret is as good as a password. It stands in the address and in no
//! error and no debug text. Show the code once, and do not keep it.
//!
//! ```
//! use qrc::payload::otp::OneTimePassword;
//!
//! let account = OneTimePassword::new("Example", "alice@example.com", "JBSWY3DPEHPK3PXP");
//! assert_eq!(
//!     account.to_uri()?,
//!     "otpauth://totp/Example:alice%40example.com?secret=JBSWY3DPEHPK3PXP&issuer=Example",
//! );
//! # Ok::<(), qrc::payload::otp::OtpError>(())
//! ```

use super::percent;

/// Why there is no address. It never repeats what was given.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtpError {
    /// The issuer or the account is empty or has a colon.
    Name,
    /// The secret is no Base32 (RFC 4648, section 6).
    Secret,
    /// The digits are not 6 or 8.
    Digits,
    /// The period is 0.
    Period,
}

impl core::fmt::Display for OtpError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            OtpError::Name => "the issuer and the account have a name without a colon",
            OtpError::Secret => "the secret is not written in Base32",
            OtpError::Digits => "a password has 6 or 8 digits",
            OtpError::Period => "a password lasts at least a second",
        })
    }
}

impl std::error::Error for OtpError {}

/// How a password is made from the secret. Google Authenticator takes SHA-1
/// whatever stands here, so choose another only for apps that you know.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpAlgorithm {
    /// What every app knows.
    #[default]
    Sha1,
    /// SHA-256.
    Sha256,
    /// SHA-512.
    Sha512,
}

/// What a password depends on beside the secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moves {
    /// The time, in steps of so many seconds (RFC 6238).
    Time(u32),
    /// How many were used (RFC 4226).
    Count(u64),
}

/// An account with one-time passwords.
#[derive(Clone, PartialEq, Eq)]
pub struct OneTimePassword {
    issuer: String,
    account: String,
    secret: String,
    algorithm: OtpAlgorithm,
    digits: u8,
    moves: Moves,
}

impl core::fmt::Debug for OneTimePassword {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OneTimePassword")
            .field("issuer", &self.issuer)
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

/// Base32 without padding: whole bytes never leave 1, 3 or 6 characters over.
fn is_base32(text: &str) -> bool {
    let plain = |b: u8| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b);
    !text.is_empty() && text.bytes().all(plain) && ![1, 3, 6].contains(&(text.len() % 8))
}

impl OneTimePassword {
    /// An account at `issuer`, with six digits that change every 30 seconds.
    /// `secret` is in Base32, with or without spaces and padding.
    #[must_use]
    pub fn new(issuer: impl Into<String>, account: impl Into<String>, secret: &str) -> Self {
        let secret = secret.trim_end_matches('=').replace(' ', "");
        OneTimePassword {
            issuer: issuer.into(),
            account: account.into(),
            secret: secret.to_ascii_uppercase(),
            algorithm: OtpAlgorithm::Sha1,
            digits: 6,
            moves: Moves::Time(30),
        }
    }

    /// Sets the algorithm.
    #[must_use]
    pub fn algorithm(mut self, algorithm: OtpAlgorithm) -> Self {
        self.algorithm = algorithm;
        self
    }

    /// Sets the digits of a password: 6 or 8.
    #[must_use]
    pub fn digits(mut self, digits: u8) -> Self {
        self.digits = digits;
        self
    }

    /// Lets a password last so many seconds.
    #[must_use]
    pub fn period(mut self, seconds: u32) -> Self {
        self.moves = Moves::Time(seconds);
        self
    }

    /// Lets each password follow the one before, whatever the time, from this
    /// count on.
    #[must_use]
    pub fn counter(mut self, count: u64) -> Self {
        self.moves = Moves::Count(count);
        self
    }

    fn check(&self) -> Result<(), OtpError> {
        let named = |name: &str| !name.trim().is_empty() && !name.contains(':');
        if !named(&self.issuer) || !named(&self.account) {
            return Err(OtpError::Name);
        }
        if !is_base32(&self.secret) {
            return Err(OtpError::Secret);
        }
        if ![6, 8].contains(&self.digits) {
            return Err(OtpError::Digits);
        }
        if self.moves == Moves::Time(0) {
            return Err(OtpError::Period);
        }
        Ok(())
    }

    /// The address for a code. What is usual is left out.
    ///
    /// # Errors
    ///
    /// Returns an [`OtpError`] that says what is wrong, and never the secret.
    pub fn to_uri(&self) -> Result<String, OtpError> {
        self.check()?;
        let (issuer, account) = (percent(&self.issuer), percent(&self.account));
        let (kind, moves) = match self.moves {
            Moves::Time(30) => ("totp", String::new()),
            Moves::Time(seconds) => ("totp", format!("&period={seconds}")),
            Moves::Count(count) => ("hotp", format!("&counter={count}")),
        };
        let algorithm = match self.algorithm {
            OtpAlgorithm::Sha1 => "",
            OtpAlgorithm::Sha256 => "&algorithm=SHA256",
            OtpAlgorithm::Sha512 => "&algorithm=SHA512",
        };
        let digits = if self.digits == 6 { "" } else { "&digits=8" };
        let secret = &self.secret;
        Ok(format!(
            "otpauth://{kind}/{issuer}:{account}?secret={secret}&issuer={issuer}{algorithm}{digits}{moves}"
        ))
    }
}
