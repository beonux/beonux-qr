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
mod kanji;
mod mask;
mod micro;
mod mode;
mod place;
#[cfg(any(test, fuzzing))]
pub(crate) mod read;
mod split;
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
    /// A version that there is not: they go from 1 to 40, and from 2 to 4 for
    /// a Micro QR code.
    NoSuchVersion,
    /// A mask that there is not: they go from 0 to 7, and from 0 to 3 for a
    /// Micro QR code.
    NoSuchMask,
}

impl fmt::Display for QrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QrError::DataTooLong => f.write_str("data too long"),
            QrError::NoSuchVersion => f.write_str("there is no such version"),
            QrError::NoSuchMask => f.write_str("there is no such mask"),
        }
    }
}

impl std::error::Error for QrError {}

/// What a code should be like, beside its level. Nothing is asked for at
/// first, and then a code is as small as it can be.
///
/// ```
/// use qrc::{EcLevel, QrCode, Wishes};
///
/// let wishes = Wishes { least_version: 5, strongest: true, ..Wishes::default() };
/// let code = QrCode::with(b"Shelf 12", EcLevel::L, &wishes)?;
/// assert_eq!((code.version(), code.level()), (5, EcLevel::H));
/// # Ok::<(), qrc::QrError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Wishes {
    /// No smaller version than this, so that a row of labels has one size. 0
    /// asks for nothing.
    pub least_version: u8,
    /// This mask, 0 to 7, in place of the one that scans best.
    pub mask: Option<u8>,
    /// A higher level where it needs no larger version.
    pub strongest: bool,
    /// Japanese letters in the mode made for them, which takes half the room.
    /// Every reader of the standard knows it, and a few do not keep to it.
    pub kanji: bool,
    /// A Micro QR code, with one eye and 13 to 17 modules wide. It holds up to
    /// 35 digits, 21 capitals or 15 other characters of ASCII, and has no
    /// level H. Not every phone reads it: try yours.
    pub micro: bool,
}

impl Wishes {
    fn check(&self) -> Result<(), QrError> {
        let (versions, masks) = if self.micro { (4, 4) } else { (40, 8) };
        if self.least_version > versions {
            return Err(QrError::NoSuchVersion);
        }
        if self.mask.is_some_and(|mask| mask >= masks) {
            return Err(QrError::NoSuchMask);
        }
        Ok(())
    }
}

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
    micro: bool,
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
        Self::with(data, level, &Wishes::default())
    }

    /// Encodes `data` in the smallest version that the [`Wishes`] allow.
    ///
    /// # Errors
    ///
    /// [`QrError::DataTooLong`] when the largest version is too small, and
    /// [`QrError::NoSuchVersion`] or [`QrError::NoSuchMask`] for a wish that
    /// cannot be met.
    pub fn with(data: &[u8], level: EcLevel, wishes: &Wishes) -> Result<Self, QrError> {
        wishes.check()?;
        let mut text = bits::Text::new(data);
        if wishes.kanji {
            text = text.with_kanji();
        }
        if wishes.micro {
            return Self::micro(&text, level, wishes);
        }
        let least = wishes.least_version.max(1);
        let (version, words) = bits::encode(&text, level, least)?;
        let above = [EcLevel::H, EcLevel::Q, EcLevel::M].into_iter();
        let mut above = above.filter(|higher| wishes.strongest && *higher > level);
        let (level, words) = above
            .find_map(|higher| {
                let fitted = bits::encode_in(&text, version, higher).ok();
                fitted.map(|(words, _)| (higher, words))
            })
            .unwrap_or((level, words));
        Ok(Self::from_words(&words, version, level, wishes.mask))
    }

    fn micro(text: &bits::Text<'_>, level: EcLevel, wishes: &Wishes) -> Result<Self, QrError> {
        let least = wishes.least_version;
        let (version, level, dark) =
            micro::encode(text, level, least, wishes.strongest, wishes.mask)?;
        let mut code = Self::from_grid(dark, version, level);
        code.micro = true;
        code.width = 9 + 2 * usize::from(version);
        Ok(code)
    }

    /// The code of the data words, with its error correction.
    fn from_words(words: &[u8], version: u8, level: EcLevel, mask: Option<u8>) -> Self {
        let words = ecc::protect(words, version, level);
        let grid = place::Grid::new(version, &words);
        Self::from_grid(mask::best(&grid, level, mask), version, level)
    }

    fn from_grid(dark: Vec<bool>, version: u8, level: EcLevel) -> Self {
        let colour = |d| if d { Color::Dark } else { Color::Light };
        QrCode {
            version,
            level,
            micro: false,
            width: place::width(version),
            modules: dark.into_iter().map(colour).collect(),
        }
    }

    /// The version, 1 to 40: each is four modules wider than the one before.
    /// For a Micro QR code 2 to 4, each two modules wider.
    #[must_use]
    pub fn version(&self) -> u8 {
        self.version
    }

    /// The error correction level.
    #[must_use]
    pub fn level(&self) -> EcLevel {
        self.level
    }

    /// Whether this is a Micro QR code.
    #[must_use]
    pub fn is_micro(&self) -> bool {
        self.micro
    }

    /// The upper left corners of the eyes, each seven modules wide: three, or
    /// one in a Micro QR code.
    pub(crate) fn eyes(&self) -> impl Iterator<Item = (usize, usize)> {
        let far = self.width - 7;
        let count = if self.micro { 1 } else { 3 };
        [(0, 0), (far, 0), (0, far)].into_iter().take(count)
    }

    /// Whether the module (`x`, `y`) lies in one of the eyes.
    pub(crate) fn in_eye(&self, x: usize, y: usize) -> bool {
        let within = |from: usize, at: usize| (from..from + 7).contains(&at);
        self.eyes()
            .any(|(left, top)| within(left, x) && within(top, y))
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
