// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Why a design cannot be drawn, in words for the person who asked.

use super::LONGEST;
use crate::QrError;

/// Why there is no picture.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DesignError {
    /// The data does not fit a code.
    Code(QrError),
    /// The inks are not darker than the paper by 4.5 to 1.
    Contrast,
    /// The text does not fit the letter b, which holds 21 characters, or 30
    /// in a web address without a path.
    LongText,
    /// A Micro QR code has one eye and little to spare: it cannot be a figure
    /// or carry a logo.
    Micro,
    /// The logo is no PNG or JPEG, or it is over 4 MiB or 4096 pixels.
    Logo,
    /// A figure has no room for a logo.
    LogoInFigure,
    /// The text is so long that no code can do without what a logo covers.
    LogoRoom,
    /// A printed side is not 1 to 5000 mm.
    Width,
    /// The caption has more than 24 characters.
    LongCaption,
    /// The caption has a character that cannot be drawn.
    Letter(char),
}

impl DesignError {
    /// What is wrong, where that needs no number.
    fn words(&self) -> &'static str {
        match self {
            DesignError::Contrast => "the colours must be darker than the paper, by 4.5 to 1",
            DesignError::LongText => {
                "the b holds 21 characters, or 30 in a web address without a path: take a shorter one"
            }
            DesignError::Micro => "a Micro QR code has no room for a figure or a logo",
            DesignError::Logo => {
                "the logo has to be a PNG or a JPEG, up to 4 MiB and 4096 pixels wide and high"
            }
            DesignError::LogoInFigure => "a figure has no room for a logo",
            DesignError::LogoRoom => "the text is too long for a code with a logo",
            _ => "a printed side is 1 to 5000 mm",
        }
    }
}

impl core::fmt::Display for DesignError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DesignError::Code(error) => error.fmt(f),
            DesignError::LongCaption => write!(f, "a caption has up to {LONGEST} characters"),
            DesignError::Letter(letter) => write!(f, "a caption cannot show {letter:?}"),
            other => f.write_str(other.words()),
        }
    }
}

impl std::error::Error for DesignError {}
