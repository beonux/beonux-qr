// Copyright © 2022-2026 QRC. All rights reserved.
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT
//!
//! # A Rust library for generating and manipulating QR code images in various formats
//!
//! [![Rust](https://kura.pro/qrc/images/banners/banner-qrc.webp)](https://qrclib.com)
//!
//! <center>
//!
//! [![Rust](https://img.shields.io/badge/rust-f04041?style=for-the-badge&labelColor=c0282d&logo=rust)](https://www.rust-lang.org)
//! [![Crates.io](https://img.shields.io/crates/v/qrc.svg?style=for-the-badge&color=success&labelColor=27A006)](https://crates.io/crates/qrc/)
//! [![Docs.rs](https://img.shields.io/badge/docs.rs-v0.0.6-success.svg?style=for-the-badge&color=8A48FF&labelColor=6F36E4)](https://docs.rs/qrc)
//! [![Lib.rs](https://img.shields.io/badge/lib.rs-v0.0.6-success.svg?style=for-the-badge&color=8A48FF&labelColor=6F36E4)](https://lib.rs/crates/qrc)
//! [![GitHub](https://img.shields.io/badge/github-555555?style=for-the-badge&labelColor=000000&logo=github)](https://github.com/sebastienrousseau/qrc)
//! [![License](https://img.shields.io/crates/l/qrc.svg?style=for-the-badge&color=007EC6&labelColor=03589B)](http://opensource.org/licenses/MIT)
//!
//! </center>
//!
//! ## Overview
//!
//! The QR Code Library (QRC) is a versatile tool for generating and
//! manipulating QR code images in various formats.
//!
//! With this library, you can easily convert your data into a QR code,
//! whether it be in the form of a string or a vector of bytes.
//!
//! Choose from popular image formats like PNG, JPG, GIF and SVG, and
//! even customize the size and color of your QR code.
//!
//! ## Features
//!
//! `QRC` features a `QRCode` struct that can be constructed with a
//! `Vec<u8>` of data or a `String` of data that will be converted to
//! a `Vec<u8>`.
//!
//! The QR code can be generated using the `to_qrcode` method, and
//! specific image formats can be generated using the `to_png`,
//! `to_jpg`, and `to_gif` methods.
//!
//! Each of these methods takes a `width` parameter and returns an
//! `ImageBuffer` containing the QR code image.
//!
//! The library encodes the QR codes itself and uses the `image` crate for
//! the picture formats.
//!
//! As of the current version, the library supports the following
//! features with the following status:
//!
//! | Feature | Description |
//! | ------- | ----------- |
//! | Library license | Apache-2.0 OR MIT |
//! | Library version | 0.0.6 |
//! | Mode Numeric | not specified |
//! | Mode Alphanumeric | not specified |
//! | Mode Byte | not specified |
//! | Mode Kanji | not specified |
//! | Mode ECI | not specified |
//! | Mode FNC1 | not specified |
//! | Mode Structured Append | not specified |
//! | Mode Hanzi | not specified |
//! | Mixing modes | not specified |
//! | QR Codes version 1 - 40 | not specified |
//! | Micro QR Codes version M1 - M4 | not specified |
//! | Find maximal error correction level | not specified |
//! | Optimize QR Codes | not specified |
//! | PNG output | supported |
//! | JPG output | supported |
//! | GIF output | supported |
//! | SVG output | supported |
//! | EPS output | not specified |
//! | PDF output | not specified |
//! | BMP output | not specified |
//! | TIFF output | not specified |
//! | WebP output | not specified |
//! | Black and white QR Codes | Yes |
//! | Colorized QR code | Yes |
//! | Animated QR Codes (GIF, APNG, WebP) | not specified |
//! | Changing size of modules (scaling factor) | not specified |
//! | Command line script | not specified |
//! | QR code resizing | supported |
//! | QR code watermarking | supported |
//! | QR code with logo | supported |
//!
//!
#![deny(dead_code)]
#![deny(missing_debug_implementations)]
#![deny(missing_docs)]
#![forbid(unsafe_code)]
#![warn(unreachable_pub)]
#![doc(
    html_favicon_url = "https://kura.pro/qrc/favicon.ico",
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
pub use code::{Color, EcLevel, QrCode, QrError};

/// The `macros` module contains functions for generating macros.
pub mod macros;

/// Structured payload builders (vCard, Wi-Fi, MeCard, EMVCo) that turn typed
/// data into the text conventions QR scanners recognise.
pub mod payload;

/// Offline "art QR" primitives: ControlNet control images and image blending.
mod art;
mod compose;
mod render;
mod svg;
mod terminal;
pub use art::BlendOptions;
pub use render::ModuleShape;

#[cfg(feature = "wasm")]
/// WASM bindings for the QRC library.
pub mod wasm;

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
}

impl Default for QRCode {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            encoding_format: "utf-8".to_string(),
            ec_level: EcLevel::M,
            shape: ModuleShape::Square,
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

    /// Tries to convert the `QRCode` data to a `QrCode` structure.
    ///
    /// # Errors
    ///
    /// Returns `QrError` if the data is too long or otherwise invalid.
    pub fn try_to_qrcode(&self) -> Result<QrCode, QrError> {
        QrCode::new(&self.data, self.ec_level)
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
    /// Falls back to `"en"`, then the first value in the map, then an empty string.
    ///
    /// # Returns
    ///
    /// A `QRCode` instance representing a multilingual QR code.
    #[must_use]
    pub fn create_multilanguage(data_map: &HashMap<String, String>, language: &str) -> Self {
        let selected_data = data_map
            .get(language)
            .or_else(|| data_map.get("en"))
            .or_else(|| data_map.values().next())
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

    /// Compresses the provided data string using Zlib compression.
    ///
    /// # Parameters
    ///
    /// * `data`: A string slice representing the data to compress.
    ///
    /// # Returns
    ///
    /// A `Vec<u8>` containing the Zlib-compressed data.
    #[must_use]
    pub fn compress_data(data: &str) -> Vec<u8> {
        compress_to_vec_zlib(data.as_bytes(), 6)
    }

    /// Generates a batch of QR codes from a vector of data strings.
    ///
    /// # Parameters
    ///
    /// * `data`: A vector of strings, each representing data for a separate QR code.
    ///
    /// # Returns
    ///
    /// A vector of `QRCode` instances.
    #[must_use]
    pub fn batch_generate_qr_codes(data: Vec<String>) -> Vec<Self> {
        data.into_iter().map(Self::from_string).collect()
    }

    /// Sets the encoding format of the QR code.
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
    pub fn set_encoding_format(&self, format: &str) -> Result<Self, &'static str> {
        if format != "utf-8" {
            return Err("Unsupported encoding format");
        }

        Ok(Self {
            data: self.data.clone(),
            encoding_format: format.to_string(),
            ec_level: self.ec_level,
            shape: self.shape,
        })
    }

    /// Retrieves the encoding format of the QR code.
    ///
    /// # Returns
    ///
    /// A string slice representing the encoding format.
    #[must_use]
    pub fn get_encoding_format(&self) -> &str {
        &self.encoding_format
    }
}
