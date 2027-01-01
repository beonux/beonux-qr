// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Offline "art QR" primitives.
//!
//! Two model-free building blocks for artistic QR codes:
//!
//! * [`QRCode::to_control_image`](crate::QRCode::to_control_image) exports a
//!   clean, high-contrast, square control image — the input a Stable Diffusion
//!   QR ControlNet (e.g. *QR Code Monster*) expects.
//! * [`QRCode::blended_with`](crate::QRCode::blended_with) weaves a supplied
//!   background image through the code's data modules while keeping finder
//!   patterns, the quiet zone, and a centre dot in every module solid, so the
//!   result can be scanned with most pictures and without any model. A busy
//!   one can still hide the code: test each result.
//!
//! Pair both with the highest error-correction level
//! ([`with_ec_level`](crate::QRCode::with_ec_level) + `EcLevel::H`) so the
//! blended regions stay recoverable.

use crate::render::{draw_scaled, full_width, QUIET, WHITE};
use crate::QrCode;
use image::{imageops, ImageBuffer, Rgba, RgbaImage};

/// Tuning for [`QRCode::blended_with`](crate::QRCode::blended_with).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendOptions {
    /// Pixels per module in the output image.
    pub module_size: u32,
    /// How strongly each module tints the background outside its centre dot,
    /// in `0.0..=1.0` (0 = image only, 1 = solid module). Higher scans more
    /// reliably; lower shows more of the image.
    pub strength: f32,
    /// Diameter of the always-solid centre dot relative to the module, in
    /// `0.0..=1.0`. The dots carry most of the scannable signal.
    pub dot_ratio: f32,
}

impl Default for BlendOptions {
    fn default() -> Self {
        BlendOptions {
            module_size: 12,
            strength: 0.75,
            dot_ratio: 0.66,
        }
    }
}

/// Renders `code` to a square, centred, high-contrast control image. The
/// modules are integer-scaled to fill `size` as closely as possible; if they
/// cannot fit, the canvas grows rather than distorting them.
#[allow(clippy::cast_possible_truncation)] // at most 185 modules
pub(crate) fn control_image(code: &QrCode, size: u32) -> RgbaImage {
    let picture = draw_scaled(code, (size / full_width(code) as u32).max(1));
    let side = size.max(picture.width());
    let edge = i64::from((side - picture.width()) / 2);
    let mut canvas = ImageBuffer::from_pixel(side, side, WHITE);
    imageops::replace(&mut canvas, &picture, edge, edge);
    canvas
}

/// Weaves `background` into `code`, returning a branded image. The
/// background is resized to the output dimensions; an empty background is
/// treated as a blank light canvas.
pub(crate) fn blend(code: &QrCode, background: &RgbaImage, opts: &BlendOptions) -> RgbaImage {
    let size = opts.module_size.max(1);
    let mut picture = draw_scaled(code, size);
    if background.width() == 0 || background.height() == 0 {
        return picture;
    }
    let side = picture.width();
    let background = imageops::resize(background, side, side, imageops::FilterType::Lanczos3);
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        let module = ((x / size) as usize, (y / size) as usize);
        if is_data(module, code) && !in_dot((x % size, y % size), size, opts.dot_ratio) {
            *pixel = mix(*background.get_pixel(x, y), *pixel, opts.strength);
        }
    }
    picture
}

/// Whether a pixel of a module `size` wide lies in its solid middle.
#[allow(clippy::cast_precision_loss)] // a module is a few pixels wide
fn in_dot((x, y): (u32, u32), size: u32, ratio: f32) -> bool {
    let away = |p: u32| p as f32 + 0.5 - size as f32 / 2.0;
    away(x).hypot(away(y)) <= size as f32 * ratio.clamp(0.0, 1.0) / 2.0
}

/// Whether a module, counted from the edge of the quiet zone, may carry the
/// picture: not the quiet zone, and not a finder pattern.
fn is_data((x, y): (usize, usize), code: &QrCode) -> bool {
    let width = code.width();
    match (x.checked_sub(QUIET), y.checked_sub(QUIET)) {
        (Some(x), Some(y)) => x < width && y < width && !code.in_eye(x, y),
        _ => false,
    }
}

/// Linearly blends `bg` toward `tint` by `strength`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 255
fn mix(bg: Rgba<u8>, tint: Rgba<u8>, strength: f32) -> Rgba<u8> {
    let s = strength.clamp(0.0, 1.0);
    let ch = |b: u8, t: u8| ((1.0 - s) * f32::from(b) + s * f32::from(t)) as u8;
    Rgba([
        ch(bg[0], tint[0]),
        ch(bg[1], tint[1]),
        ch(bg[2], tint[2]),
        255,
    ])
}
