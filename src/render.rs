// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From modules to pixels, always with the quiet zone around the code.

use crate::{Color, QRCode, QrCode};
use image::{DynamicImage, ImageBuffer, ImageError, ImageFormat, Rgba, RgbaImage};
use std::io::Cursor;

/// Light modules around the code: a scanner needs four to find it.
pub(crate) const QUIET: usize = 4;

pub(crate) const BLACK: Rgba<u8> = Rgba([0, 0, 0, 255]);
pub(crate) const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);

/// Shape used to render each QR code module.
///
/// The three finder patterns are always solid, whatever the shape: a scanner
/// finds the code by them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModuleShape {
    /// Standard square modules (default).
    #[default]
    Square,
    /// Squares with rounded corners.
    RoundedSquare,
    /// Circular modules.
    Circle,
    /// Diamond-shaped modules.
    Diamond,
}

impl ModuleShape {
    /// Whether the point (`u`, `v`) of a module one wide belongs to the shape.
    fn covers(self, u: f64, v: f64) -> bool {
        let (a, b) = ((u - 0.5).abs(), (v - 0.5).abs());
        match self {
            ModuleShape::Square => true,
            ModuleShape::RoundedSquare => {
                a <= 0.2 || b <= 0.2 || (a - 0.2).hypot(b - 0.2) <= CORNER
            }
            ModuleShape::Circle => a.hypot(b) <= 0.5,
            ModuleShape::Diamond => a + b <= 0.5,
        }
    }
}

/// Radius of a rounded square's corners, in modules.
pub(crate) const CORNER: f64 = 0.3;

/// Whether (`x`, `y`) lies in one of the three finder patterns.
pub(crate) fn in_finder(x: usize, y: usize, width: usize) -> bool {
    let (left, right) = (x < 7, x + 7 >= width);
    let (top, bottom) = (y < 7, y + 7 >= width);
    (top && (left || right)) || (bottom && left)
}

/// Modules along one side with the quiet zone.
pub(crate) fn full_width(code: &QrCode) -> usize {
    code.width() + 2 * QUIET
}

/// Where a pixel lies: its module, `None` in the quiet zone, and how far in
/// the module its centre is, 0 to 1.
type Spot = (Option<usize>, f64);

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)] // positive, and at most 185
fn spots(size: u32, modules: usize) -> Vec<Spot> {
    let per_pixel = (modules + 2 * QUIET) as f64 / f64::from(size);
    (0..size)
        .map(|p| {
            let place = (f64::from(p) + 0.5) * per_pixel;
            let module = (place as usize).checked_sub(QUIET).filter(|m| *m < modules);
            (module, place.fract())
        })
        .collect()
}

/// Draws `code` with its quiet zone, `width` by `height` pixels.
pub(crate) fn draw(code: &QrCode, (width, height): (u32, u32), shape: ModuleShape) -> RgbaImage {
    let (columns, rows) = (spots(width, code.width()), spots(height, code.width()));
    let is_dark = |x: u32, y: u32| {
        let ((mx, u), (my, v)) = (columns[x as usize], rows[y as usize]);
        let (Some(mx), Some(my)) = (mx, my) else {
            return false;
        };
        code[(mx, my)] == Color::Dark && (shape.covers(u, v) || in_finder(mx, my, code.width()))
    };
    ImageBuffer::from_fn(
        width,
        height,
        |x, y| if is_dark(x, y) { BLACK } else { WHITE },
    )
}

/// Draws `code` in square modules of `pixels` by `pixels`.
#[allow(clippy::cast_possible_truncation)] // at most 185 modules
pub(crate) fn draw_scaled(code: &QrCode, pixels: u32) -> RgbaImage {
    let side = full_width(code) as u32 * pixels;
    draw(code, (side, side), ModuleShape::Square)
}

/// Pictures made of pixels.
///
/// Every picture is `width` pixels wide and high and holds the code with its
/// quiet zone of four light modules, so it scans on any background. Give each
/// module at least two pixels.
///
/// # Panics
///
/// Like [`to_qrcode`](Self::to_qrcode), all of them panic when the data does
/// not fit in a QR code. Check with [`try_to_qrcode`](Self::try_to_qrcode).
impl QRCode {
    /// Converts the `QRCode` to a PNG image.
    ///
    /// # Examples
    ///
    /// ```
    /// use qrc::QRCode;
    ///
    /// let qr = QRCode::from_string("Hello, world!".to_string());
    /// let png_image = qr.to_png(256);
    /// ```
    #[must_use]
    pub fn to_png(&self, width: u32) -> RgbaImage {
        self.to_image(width)
    }

    /// Returns the raw RGBA image buffer for the QR code.
    #[must_use]
    pub fn to_image(&self, width: u32) -> RgbaImage {
        self.resized(width, width)
    }

    /// Draws the QR code at the given width and height.
    #[must_use]
    pub fn resized(&self, width: u32, height: u32) -> RgbaImage {
        draw(&self.to_qrcode(), (width, height), self.shape)
    }

    /// Renders the QR code and encodes it to `format`, returning the bytes.
    fn encoded_bytes(&self, width: u32, format: ImageFormat) -> Result<Vec<u8>, ImageError> {
        let mut buf = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(self.to_image(width)).write_to(&mut buf, format)?;
        Ok(buf.into_inner())
    }

    /// Returns the PNG-encoded bytes of the QR code.
    ///
    /// # Errors
    ///
    /// Returns an [`image::ImageError`] if encoding fails, for example for a
    /// `width` of `0`, which is not a valid PNG size.
    pub fn to_png_bytes(&self, width: u32) -> Result<Vec<u8>, ImageError> {
        self.encoded_bytes(width, ImageFormat::Png)
    }

    /// Returns GIF-encoded bytes of the QR code.
    ///
    /// # Errors
    ///
    /// Returns an [`image::ImageError`] if GIF encoding fails.
    pub fn to_gif(&self, width: u32) -> Result<Vec<u8>, ImageError> {
        self.encoded_bytes(width, ImageFormat::Gif)
    }

    /// Returns JPEG-encoded bytes (quality 85) of the QR code.
    ///
    /// # Errors
    ///
    /// Returns an [`image::ImageError`] if encoding fails, for example for a
    /// `width` of `0`, which is not a valid JPEG size.
    pub fn to_jpg(&self, width: u32) -> Result<Vec<u8>, ImageError> {
        self.to_jpg_with_quality(width, 85)
    }

    /// Returns JPEG-encoded bytes at a custom quality (1-100).
    ///
    /// # Errors
    ///
    /// Returns an [`image::ImageError`] if encoding fails, for example for a
    /// `width` of `0`, which is not a valid JPEG size.
    pub fn to_jpg_with_quality(&self, width: u32, quality: u8) -> Result<Vec<u8>, ImageError> {
        let rgb = DynamicImage::ImageRgba8(self.to_image(width)).to_rgb8();
        let mut buf = Cursor::new(Vec::new());
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality).encode_image(&rgb)?;
        Ok(buf.into_inner())
    }

    /// Colours the dark modules, one pixel for each module.
    ///
    /// This is the bare code, as wide as [`QrCode::width`] and without a quiet
    /// zone: scale it by whole numbers and put it on a light ground with four
    /// modules around it.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // at most 177 modules
    pub fn colorized(&self, color: Rgba<u8>) -> RgbaImage {
        let code = self.to_qrcode();
        let side = code.width() as u32;
        ImageBuffer::from_fn(side, side, |x, y| match code[(x as usize, y as usize)] {
            Color::Dark => color,
            Color::Light => WHITE,
        })
    }
}
