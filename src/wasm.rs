// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! WASM bindings for the QRC library.

use wasm_bindgen::prelude::*;

use crate::{EcLevel, ModuleShape, QRCode};

/// A QR code generator for use from JavaScript / WASM.
#[wasm_bindgen]
#[derive(Debug)]
pub struct WasmQRCode {
    inner: QRCode,
}

#[wasm_bindgen]
impl WasmQRCode {
    /// Creates a new `WasmQRCode` from a string.
    #[wasm_bindgen(constructor)]
    pub fn new(data: &str) -> Self {
        Self {
            inner: QRCode::from_string(data.to_string()),
        }
    }

    /// Sets the error correction level.
    ///
    /// Valid values: `"L"`, `"M"`, `"Q"`, `"H"`.
    ///
    /// # Errors
    ///
    /// Throws a string for any other value.
    #[wasm_bindgen(js_name = "setEcLevel")]
    pub fn set_ec_level(&mut self, level: &str) -> Result<(), String> {
        self.inner.ec_level = match level {
            "L" => EcLevel::L,
            "M" => EcLevel::M,
            "Q" => EcLevel::Q,
            "H" => EcLevel::H,
            _ => return Err(format!("the level is one of L, M, Q, H, not \"{level}\"")),
        };
        Ok(())
    }

    /// Sets the module shape.
    ///
    /// Valid values: `"square"`, `"rounded"`, `"circle"`, `"diamond"`.
    ///
    /// # Errors
    ///
    /// Throws a string for any other value.
    #[wasm_bindgen(js_name = "setShape")]
    pub fn set_shape(&mut self, shape: &str) -> Result<(), String> {
        self.inner.shape = match shape {
            "square" => ModuleShape::Square,
            "rounded" => ModuleShape::RoundedSquare,
            "circle" => ModuleShape::Circle,
            "diamond" => ModuleShape::Diamond,
            _ => {
                return Err(format!(
                    "the shape is one of square, rounded, circle, diamond, not \"{shape}\""
                ))
            }
        };
        Ok(())
    }

    /// Returns the QR code as an SVG string.
    ///
    /// # Errors
    ///
    /// Throws a string when the text does not fit a code.
    #[wasm_bindgen(js_name = "toSvg")]
    pub fn to_svg(&self, width: u32) -> Result<String, String> {
        self.fits()?;
        Ok(self.inner.to_svg(width))
    }

    /// Returns PNG-encoded bytes.
    ///
    /// # Errors
    ///
    /// Throws a string when the text does not fit a code, or the width is 0.
    #[wasm_bindgen(js_name = "toPngBytes")]
    pub fn to_png_bytes(&self, width: u32) -> Result<Vec<u8>, String> {
        self.fits()?;
        self.inner.to_png_bytes(width).map_err(|e| e.to_string())
    }

    /// Returns JPEG-encoded bytes (quality 85).
    ///
    /// # Errors
    ///
    /// Throws a string when the text does not fit a code, or the width is 0.
    #[wasm_bindgen(js_name = "toJpg")]
    pub fn to_jpg(&self, width: u32) -> Result<Vec<u8>, String> {
        self.fits()?;
        self.inner.to_jpg(width).map_err(|e| e.to_string())
    }
}

impl WasmQRCode {
    /// An error instead of the panic that would end the whole module.
    fn fits(&self) -> Result<(), String> {
        let code = self.inner.try_to_qrcode();
        code.map(|_| ()).map_err(|e| e.to_string())
    }
}
