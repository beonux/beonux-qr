// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! One text in several codes that say they belong together (ISO/IEC 18004,
//! clause 8, "structured append").

use super::bits::{self, Text};
use super::{EcLevel, QrCode, QrError, Wishes};

/// The most codes that can belong together.
const MOST: usize = 16;

/// The longest beginning of `data` that fits one code and cuts no letter.
fn beginning(data: &[u8], level: EcLevel, version: u8) -> usize {
    let text = core::str::from_utf8(data).ok();
    let whole = |at: &usize| text.is_none_or(|text| text.is_char_boundary(*at));
    let fits = |at: usize| {
        let text = Text::new(&data[..at]).part(0, MOST, 0);
        bits::encode_in(&text, version, level).is_ok()
    };
    // `low` fits and `high` does not.
    let (mut low, mut high) = (0, data.len() + 1);
    while high - low > 1 {
        let middle = low.midpoint(high);
        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    (0..=low).rev().find(whole).unwrap_or(0)
}

/// `data` cut into pieces that each fit one code of `version`.
fn pieces(mut data: &[u8], level: EcLevel, version: u8) -> Result<Vec<&[u8]>, QrError> {
    let mut found = Vec::new();
    while !data.is_empty() {
        let end = beginning(data, level, version);
        if end == 0 || found.len() == MOST {
            return Err(QrError::DataTooLong);
        }
        let (piece, rest) = data.split_at(end);
        found.push(piece);
        data = rest;
    }
    Ok(found)
}

impl QrCode {
    /// Encodes `data` in up to 16 codes of one `version`, for a text that is
    /// too long for one code or a place too small for a large one. A scanner
    /// that knows such codes reads them in any order and shows one text; many
    /// phones show only the part in front of them.
    ///
    /// Data that fits one code of this version becomes one plain code.
    ///
    /// # Errors
    ///
    /// [`QrError::NoSuchVersion`] when `version` is not 1 to 40, and
    /// [`QrError::DataTooLong`] when 16 codes are not enough.
    ///
    /// ```
    /// use qrc::{EcLevel, QrCode};
    ///
    /// let codes = QrCode::split(&[b'a'; 300], EcLevel::M, 5)?;
    /// assert_eq!(codes.len(), 4);
    /// assert!(codes.iter().all(|code| code.version() == 5));
    /// # Ok::<(), qrc::QrError>(())
    /// ```
    pub fn split(data: &[u8], level: EcLevel, version: u8) -> Result<Vec<Self>, QrError> {
        if !(1..=40).contains(&version) {
            return Err(QrError::NoSuchVersion);
        }
        let wishes = Wishes {
            least_version: version,
            ..Wishes::default()
        };
        match Self::with(data, level, &wishes) {
            Ok(code) if code.version == version => return Ok(vec![code]),
            _ => {}
        }
        let pieces = pieces(data, level, version)?;
        let parity = data.iter().fold(0, |sum, byte| sum ^ byte);
        let code = |(at, piece): (usize, &&[u8])| {
            let text = Text::new(piece).part(at, pieces.len(), parity);
            let made = bits::encode_in(&text, version, level);
            made.map(|(words, _)| Self::from_words(&words, version, level, None))
        };
        pieces.iter().enumerate().map(code).collect()
    }
}
