// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! QR codes, encoded, styled and drawn without `unsafe` code.
//!
//! [`QRCode`] holds the data, the error correction level and the shape of
//! the modules, and draws PNG, JPEG, GIF, SVG or half blocks for a terminal.
//! [`QrCode`] is the encoded code itself, module by module, for programs
//! that draw on their own.
//!
//! ```
//! use qrc::{EcLevel, QRCode};
//!
//! let code = QRCode::from_string("https://example.com".to_string())
//!     .with_ec_level(EcLevel::Q);
//! let svg = code.to_svg(256);
//! assert!(svg.starts_with("<svg"));
//! ```
//!
//! # What it encodes
//!
//! QR code model 2, versions 1 to 40, at the levels L, M, Q and H. Digits,
//! the 45 letters of the alphanumeric mode and bytes are mixed so that the
//! code is as small as it can be. Text outside ASCII is marked as UTF-8
//! (ECI 26). Kanji mode, Micro QR, FNC1 and structured append are not
//! supported.
//!
//! # Data that is too long
//!
//! The largest code holds 7089 digits, 4296 letters or 2953 bytes at level
//! L, and less at the higher levels. [`QRCode::try_to_qrcode`] returns
//! [`QrError::DataTooLong`] for more; the functions that draw panic, so
//! check first when the data comes from outside.
//!
//! # Features
//!
//! `wasm` adds bindings for browsers. Nothing is on by default.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![deny(dead_code)]
#![deny(missing_debug_implementations)]
#![warn(unreachable_pub)]
#![doc(
    html_favicon_url = "https://cloudcdn.pro/qrc/v1/logos/qrc.svg",
    html_logo_url = "https://cloudcdn.pro/qrc/v1/logos/qrc.svg",
    html_root_url = "https://docs.rs/qrc"
)]
#![crate_name = "qrc"]

use miniz_oxide::deflate::compress_to_vec_zlib;

use std::collections::HashMap;

mod code;
#[cfg(fuzzing)]
#[doc(hidden)]
pub use code::read;
pub use code::{Color, EcLevel, QrCode, QrError, Wishes};

/// The `macros` module contains functions for generating macros.
pub mod macros;

/// Structured payload builders (vCard, Wi-Fi, MeCard, EMVCo) that turn typed
/// data into the text conventions QR scanners recognise.
pub mod payload;

/// Offline "art QR" primitives: ControlNet control images and image blending.
mod art;
mod compose;
pub mod design;
mod old_names;
mod render;
mod svg;
mod terminal;
pub use art::BlendOptions;
pub use render::ModuleShape;

#[cfg(feature = "wasm")]
/// WASM bindings for the QRC library.
pub mod wasm;

/// The examples of the README are tests too, so they cannot go out of date.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

/// Represents a QR code containing data.
///
/// This struct can be used to generate QR code images in various formats.
/// It supports encoding data as a QR code and rendering it in formats like PNG, JPG, and SVG.
///
/// # Examples
///
/// ```
/// use qrc::QRCode;
///
/// // Create a new QR code with text data
/// let qr = QRCode::new("Hello, world!".as_bytes().to_vec());
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct QRCode {
    /// The `data` field holds the data to be encoded in the QR code.
    pub data: Vec<u8>,
    /// The `encoding_format` field holds the encoding format of the QR code.
    encoding_format: String,
    /// Error correction level for the QR code.
    pub ec_level: EcLevel,
    /// Shape used for rendering individual QR modules.
    pub shape: ModuleShape,
    /// What else the code should be like.
    pub wishes: Wishes,
}

impl Default for QRCode {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            encoding_format: "utf-8".to_string(),
            ec_level: EcLevel::M,
            shape: ModuleShape::Square,
            wishes: Wishes::default(),
        }
    }
}

impl QRCode {
    /// Creates a new `QRCode` instance with the given data.
    ///
    /// # Examples
    ///
    /// ```
    /// use qrc::QRCode;
    ///
    /// let qr = QRCode::new("Hello, world!".as_bytes().to_vec());
    /// ```
    #[must_use]
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            data,
            encoding_format: "utf-8".to_string(),
            ec_level: EcLevel::M,
            shape: ModuleShape::Square,
            wishes: Wishes::default(),
        }
    }

    /// Creates a new `QRCode` instance by converting the given string data
    /// into a vector of bytes.
    #[must_use]
    pub fn from_string(data: String) -> Self {
        Self {
            data: data.into_bytes(),
            encoding_format: "utf-8".to_string(),
            ec_level: EcLevel::M,
            shape: ModuleShape::Square,
            wishes: Wishes::default(),
        }
    }

    /// Creates a new `QRCode` instance from a vector of bytes.
    #[must_use]
    pub fn from_bytes(data: Vec<u8>) -> Self {
        Self {
            data,
            encoding_format: "utf-8".to_string(),
            ec_level: EcLevel::M,
            shape: ModuleShape::Square,
            wishes: Wishes::default(),
        }
    }

    /// Sets the error correction level (builder pattern).
    ///
    /// # Examples
    ///
    /// ```
    /// use qrc::{QRCode, EcLevel};
    ///
    /// let qr = QRCode::from_string("Hello".to_string())
    ///     .with_ec_level(EcLevel::H);
    /// assert_eq!(qr.ec_level, EcLevel::H);
    /// ```
    #[must_use]
    pub fn with_ec_level(mut self, ec_level: EcLevel) -> Self {
        self.ec_level = ec_level;
        self
    }

    /// Sets the module shape (builder pattern).
    ///
    /// # Examples
    ///
    /// ```
    /// use qrc::{QRCode, ModuleShape};
    ///
    /// let qr = QRCode::from_string("Hello".to_string())
    ///     .with_shape(ModuleShape::Circle);
    /// assert_eq!(qr.shape, ModuleShape::Circle);
    /// ```
    #[must_use]
    pub fn with_shape(mut self, shape: ModuleShape) -> Self {
        self.shape = shape;
        self
    }

    /// Sets the [`Wishes`] for the code (builder pattern). The letter b of
    /// Beonux has a size of its own and takes none.
    ///
    /// # Examples
    ///
    /// ```
    /// use qrc::{QRCode, Wishes};
    ///
    /// let wishes = Wishes { micro: true, ..Wishes::default() };
    /// let qr = QRCode::from_string("SHELF 12".to_string()).with_wishes(wishes);
    /// assert_eq!(qr.to_qrcode().width(), 15);
    /// ```
    #[must_use]
    pub fn with_wishes(mut self, wishes: Wishes) -> Self {
        self.wishes = wishes;
        self
    }

    /// Tries to convert the `QRCode` data to a `QrCode` structure.
    ///
    /// # Errors
    ///
    /// Returns `QrError` if the data is too long or otherwise invalid.
    pub fn try_to_qrcode(&self) -> Result<QrCode, QrError> {
        QrCode::with(&self.data, self.ec_level, &self.wishes)
    }

    /// Converts the `QRCode` data to a `QrCode` structure.
    ///
    /// # Panics
    ///
    /// Panics if the data cannot be encoded as a valid QR code.
    /// Use [`try_to_qrcode`](Self::try_to_qrcode) for a fallible alternative.
    #[must_use]
    pub fn to_qrcode(&self) -> QrCode {
        self.try_to_qrcode().expect("Failed to encode QR code")
    }

    /// Creates a multilingual QR code based on a map of language codes to data strings.
    ///
    /// # Parameters
    ///
    /// * `data_map`: A `HashMap` mapping language codes (`String`) to data (`String`).
    /// * `language`: The preferred language code (e.g. `"en"`).
    ///
    /// Falls back to `"en"`, then the first language in alphabetical order, then an empty string.
    ///
    /// # Returns
    ///
    /// A `QRCode` instance representing a multilingual QR code.
    #[must_use]
    pub fn from_translations(data_map: &HashMap<String, String>, language: &str) -> Self {
        let selected_data = data_map
            .get(language)
            .or_else(|| data_map.get("en"))
            .or_else(|| data_map.iter().min().map(|(_, text)| text))
            .map_or("", String::as_str);
        Self::from_string(selected_data.to_string())
    }

    /// Creates a QR code of `initial_data`.
    ///
    /// Up to version 0.0.8 this put the data behind the address of a server
    /// that was only a placeholder, so no such code ever worked, and scanning
    /// one sent its data to a stranger.
    #[deprecated(
        since = "0.0.9",
        note = "a printed code cannot change: use `from_string` with an address of your own that redirects"
    )]
    #[must_use]
    pub fn create_dynamic(initial_data: &str) -> Self {
        Self::from_string(initial_data.to_string())
    }

    /// The given text, compressed with Zlib.
    ///
    /// # Parameters
    ///
    /// * `data`: A string slice representing the data to compress.
    ///
    /// # Returns
    ///
    /// A `Vec<u8>` containing the Zlib-compressed data.
    #[must_use]
    pub fn compressed(data: &str) -> Vec<u8> {
        compress_to_vec_zlib(data.as_bytes(), 6)
    }

    /// Creates one QR code for each of the given texts.
    ///
    /// # Parameters
    ///
    /// * `data`: A vector of strings, each representing data for a separate QR code.
    ///
    /// # Returns
    ///
    /// A vector of `QRCode` instances.
    #[must_use]
    pub fn from_strings(data: Vec<String>) -> Vec<Self> {
        data.into_iter().map(Self::from_string).collect()
    }

    /// Returns this QR code with another encoding format.
    ///
    /// # Parameters
    ///
    /// * `format`: A string slice representing the encoding format.
    ///
    /// # Returns
    ///
    /// A `Result` which is either a new `QRCode` instance with updated encoding or an error string.
    ///
    /// # Errors
    ///
    /// Returns an error if the encoding format is not `"utf-8"`.
    pub fn with_encoding_format(&self, format: &str) -> Result<Self, &'static str> {
        if format != "utf-8" {
            return Err("Unsupported encoding format");
        }

        Ok(Self {
            data: self.data.clone(),
            encoding_format: format.to_string(),
            ec_level: self.ec_level,
            shape: self.shape,
            wishes: self.wishes,
        })
    }

    /// The encoding format of the QR code.
    ///
    /// # Returns
    ///
    /// A string slice representing the encoding format.
    #[must_use]
    pub fn encoding_format(&self) -> &str {
        &self.encoding_format
    }
}
