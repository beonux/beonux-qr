// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Codes together with other pictures.

use crate::art::{self, BlendOptions};
use crate::render::{draw_scaled, WHITE};
use crate::QRCode;
use image::{imageops, ImageBuffer, Rgba, RgbaImage};

/// Pixels per module where the caller does not choose.
const MODULE_PX: u32 = 10;

/// `top` over `under`, by the opacity of `top`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 255
fn over(top: Rgba<u8>, under: Rgba<u8>) -> Rgba<u8> {
    let alpha = f32::from(top[3]) / 255.0;
    let mix = |a: u8, b: u8| (alpha * f32::from(a) + (1.0 - alpha) * f32::from(b)).round() as u8;
    Rgba([
        mix(top[0], under[0]),
        mix(top[1], under[1]),
        mix(top[2], under[2]),
        mix(255, under[3]),
    ])
}

impl QRCode {
    /// Adds a watermark image to the QR code.
    ///
    /// The watermark goes to the lower right corner, where no finder pattern
    /// is, and is blended by its opacity. What does not fit is cut off.
    ///
    /// # Parameters
    ///
    /// * `img`: A mutable reference to the `RgbaImage` of the QR code.
    /// * `watermark`: A reference to the watermark `RgbaImage`.
    pub fn add_image_watermark(img: &mut RgbaImage, watermark: &RgbaImage) {
        let left = img.width().saturating_sub(watermark.width());
        let top = img.height().saturating_sub(watermark.height());
        for (x, y, pixel) in watermark.enumerate_pixels() {
            if let Some(under) = img.get_pixel_mut_checked(left + x, top + y) {
                *under = over(*pixel, *under);
            }
        }
    }

    /// Overlays an image at the centre of the QR code (e.g. a logo).
    ///
    /// The code is drawn with ten pixels for each module and its quiet zone.
    /// Fully transparent pixels of the overlay are skipped. Keep the overlay
    /// small (about the central fifth) and pair it with a high error
    /// correction level so the result stays scannable.
    ///
    /// # Panics
    ///
    /// When the data does not fit in a QR code.
    #[must_use]
    pub fn overlaid_with(&self, overlay: &RgbaImage) -> RgbaImage {
        let mut picture = draw_scaled(&self.to_qrcode(), MODULE_PX);
        let left = picture.width().saturating_sub(overlay.width()) / 2;
        let top = picture.height().saturating_sub(overlay.height()) / 2;
        for (x, y, pixel) in overlay.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
            if let Some(under) = picture.get_pixel_mut_checked(left + x, top + y) {
                *under = *pixel;
            }
        }
        picture
    }

    /// Draws several codes side by side in one picture, each with its quiet
    /// zone and ten pixels for each module.
    ///
    /// # Errors
    ///
    /// Returns an error if `codes` is empty.
    ///
    /// # Panics
    ///
    /// When the data of one of them does not fit in a QR code.
    ///
    /// ```
    /// use qrc::QRCode;
    ///
    /// let codes = QRCode::from_strings(vec!["one".into(), "two".into()]);
    /// let strip = QRCode::combined(&codes)?;
    /// assert_eq!(strip.dimensions(), (2 * 290, 290));
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn combined(codes: &[Self]) -> Result<RgbaImage, &'static str> {
        let pictures: Vec<RgbaImage> = codes
            .iter()
            .map(|code| draw_scaled(&code.to_qrcode(), MODULE_PX))
            .collect();
        let height = pictures.iter().map(RgbaImage::height).max();
        let height = height.ok_or("No QR codes to combine")?;
        let width = pictures.iter().map(RgbaImage::width).sum();
        let mut strip = ImageBuffer::from_pixel(width, height, WHITE);
        let mut left = 0;
        for picture in &pictures {
            imageops::replace(&mut strip, picture, i64::from(left), 0);
            left += picture.width();
        }
        Ok(strip)
    }

    /// Exports a square, high-contrast control image for a Stable Diffusion QR
    /// ControlNet (e.g. *QR Code Monster*).
    ///
    /// The modules are integer-scaled and centred on a `size`×`size` canvas with
    /// a 4-module quiet zone; if they cannot fit exactly, the canvas grows to the
    /// next whole module rather than distorting them. Pair with
    /// [`with_ec_level`](Self::with_ec_level) + `EcLevel::H` so the model has the
    /// most redundancy to hide art behind.
    ///
    /// ```
    /// use qrc::{QRCode, EcLevel};
    ///
    /// let img = QRCode::from_string("https://example.com".to_string())
    ///     .with_ec_level(EcLevel::H)
    ///     .to_control_image(768);
    /// assert!(img.width() >= 768 && img.width() == img.height());
    /// ```
    #[must_use]
    pub fn to_control_image(&self, size: u32) -> RgbaImage {
        art::control_image(&self.to_qrcode(), size)
    }

    /// Weaves a `background` image through the code's data modules, returning a
    /// branded "art QR" with no model required. Whether a scanner still reads it
    /// depends on the picture: test each one.
    ///
    /// Finder patterns, the quiet zone, and a centre dot in every module stay
    /// solid; everything else blends the background toward the module colour by
    /// [`BlendOptions::strength`]. Use [`with_ec_level`](Self::with_ec_level) +
    /// `EcLevel::H` so the blended regions stay recoverable.
    ///
    /// ```
    /// use qrc::{QRCode, EcLevel, BlendOptions};
    /// use image::{ImageBuffer, Rgba};
    ///
    /// let bg = ImageBuffer::from_pixel(64, 64, Rgba([0, 120, 220, 255]));
    /// let art = QRCode::from_string("https://example.com".to_string())
    ///     .with_ec_level(EcLevel::H)
    ///     .blended_with(&bg, &BlendOptions::default());
    /// assert_eq!(art.width(), art.height());
    /// ```
    #[must_use]
    pub fn blended_with(&self, background: &RgbaImage, opts: &BlendOptions) -> RgbaImage {
        art::blend(&self.to_qrcode(), background, opts)
    }
}
