// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The names that functions had up to version 0.0.8. They stay for one
//! release, so that programs still build and say what to write instead.

use crate::{BlendOptions, QRCode};
use image::{Rgba, RgbaImage};
use std::collections::HashMap;

#[allow(missing_docs)] // the note of each says where its documentation is
impl QRCode {
    // Name asked for by programs written for 0.0.8.
    #[deprecated(since = "0.0.9", note = "use `encoding_format`")]
    #[must_use]
    pub fn get_encoding_format(&self) -> &str {
        self.encoding_format()
    }

    #[allow(clippy::missing_errors_doc)]
    #[deprecated(since = "0.0.9", note = "use `with_encoding_format`")]
    pub fn set_encoding_format(&self, format: &str) -> Result<Self, &'static str> {
        self.with_encoding_format(format)
    }

    #[deprecated(since = "0.0.9", note = "use `from_translations`")]
    #[must_use]
    pub fn create_multilanguage(data_map: &HashMap<String, String>, language: &str) -> Self {
        Self::from_translations(data_map, language)
    }

    #[deprecated(since = "0.0.9", note = "use `from_strings`")]
    #[must_use]
    pub fn batch_generate_qr_codes(data: Vec<String>) -> Vec<Self> {
        Self::from_strings(data)
    }

    #[deprecated(since = "0.0.9", note = "use `compressed`")]
    #[must_use]
    pub fn compress_data(data: &str) -> Vec<u8> {
        Self::compressed(data)
    }

    #[allow(clippy::missing_errors_doc)]
    #[deprecated(since = "0.0.9", note = "use `combined`")]
    pub fn combine_qr_codes(codes: &[Self]) -> Result<RgbaImage, &'static str> {
        Self::combined(codes)
    }

    #[deprecated(since = "0.0.9", note = "use `colorized`")]
    #[must_use]
    pub fn colorize(&self, color: Rgba<u8>) -> RgbaImage {
        self.colorized(color)
    }

    #[deprecated(since = "0.0.9", note = "use `resized`")]
    #[must_use]
    pub fn resize(&self, width: u32, height: u32) -> RgbaImage {
        self.resized(width, height)
    }

    #[deprecated(since = "0.0.9", note = "use `overlaid_with`")]
    #[must_use]
    pub fn overlay_image(&self, overlay: &RgbaImage) -> RgbaImage {
        self.overlaid_with(overlay)
    }

    #[deprecated(since = "0.0.9", note = "use `blended_with`")]
    #[must_use]
    pub fn blend_image(&self, background: &RgbaImage, opts: &BlendOptions) -> RgbaImage {
        self.blended_with(background, opts)
    }
}
