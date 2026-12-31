// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The encoder: from bytes to the dark and light modules of a QR code
//! (ISO/IEC 18004, model 2, versions 1 to 40).
//!
//! The data takes four steps, one module each: [`bits`] turns it into the
//! shortest row of bits, [`ecc`] adds the error correction, [`place`] puts
//! both on the grid, [`mask`] picks the pattern that scans best.

mod bits;
mod ecc;
pub(crate) mod hollow;
mod mask;
mod place;
#[cfg(any(test, fuzzing))]
pub(crate) mod read;
mod step;
#[cfg(fuzzing)]
pub use read::read;

use core::fmt;
use core::ops::Index;

/// How much of a code may be dirty or covered and still be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EcLevel {
    /// Low: about 7 percent.
    L,
    /// Medium: about 15 percent. The default of [`QRCode`](crate::QRCode).
    M,
    /// Quartile: about 25 percent.
    Q,
    /// High: about 30 percent.
    H,
}

/// The colour of one module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Color {
    /// A light module.
    Light,
    /// A dark module.
    Dark,
}

/// Why data cannot become a QR code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum QrError {
    /// More data than the largest code holds at the chosen level.
    DataTooLong,
}

impl fmt::Display for QrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QrError::DataTooLong => f.write_str("data too long"),
        }
    }
}

impl std::error::Error for QrError {}

/// An encoded QR code: a square of modules, without its quiet zone.
///
/// ```
/// use qrc::{Color, EcLevel, QrCode};
///
/// let code = QrCode::new(b"https://qrclib.com", EcLevel::M)?;
/// assert_eq!((code.version(), code.width()), (2, 25));
/// assert_eq!(code[(0, 0)], Color::Dark, "the corner of a finder pattern");
/// # Ok::<(), qrc::QrError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrCode {
    version: u8,
    level: EcLevel,
    width: usize,
    modules: Vec<Color>,
}

impl QrCode {
    /// Encodes `data` in the smallest version that holds it.
    ///
    /// Text with letters outside ASCII is marked as UTF-8, so that a scanner
    /// does not have to guess.
    ///
    /// # Errors
    ///
    /// [`QrError::DataTooLong`] when even version 40 is too small.
    pub fn new(data: &[u8], level: EcLevel) -> Result<Self, QrError> {
        let (version, words) = bits::encode(data, level)?;
        let words = ecc::protect(&words, version, level);
        let grid = place::Grid::new(version, &words);
        Ok(Self::from_grid(mask::best(&grid, level), version, level))
    }

    fn from_grid(dark: Vec<bool>, version: u8, level: EcLevel) -> Self {
        let colour = |d| if d { Color::Dark } else { Color::Light };
        QrCode {
            version,
            level,
            width: place::width(version),
            modules: dark.into_iter().map(colour).collect(),
        }
    }

    /// The version, 1 to 40: each is four modules wider than the one before.
    #[must_use]
    pub fn version(&self) -> u8 {
        self.version
    }

    /// The error correction level.
    #[must_use]
    pub fn level(&self) -> EcLevel {
        self.level
    }

    /// The middles of the small squares, by which a scanner straightens the
    /// code.
    pub(crate) fn small_squares(&self) -> Vec<(usize, usize)> {
        place::small_squares(self.version)
    }

    /// Modules along one side, without the quiet zone.
    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }
}

impl Index<(usize, usize)> for QrCode {
    type Output = Color;

    /// The module in column `x` and row `y`.
    ///
    /// # Panics
    ///
    /// When `x` or `y` is not less than [`width`](QrCode::width).
    fn index(&self, (x, y): (usize, usize)) -> &Color {
        assert!(x < self.width && y < self.width, "outside the code");
        &self.modules[y * self.width + x]
    }
}

#[cfg(test)]
mod tests;
