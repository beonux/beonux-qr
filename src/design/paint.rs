// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From a list of parts to an SVG or to pixels, so that both show the same.

use super::Rgb;
use image::{ImageBuffer, ImageError, ImageFormat, Rgba, RgbaImage};
use std::fmt::Write as _;
use std::io::Cursor;

/// What a part looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Form {
    /// A rectangle whose corners have these radii, clockwise from the upper
    /// left. Half the side of a square makes a disc.
    Corners([f64; 4]),
    /// A square on its corner.
    Diamond,
}

/// One thing to draw, in modules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Part {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub form: Form,
    pub colour: Rgb,
}

impl Part {
    /// Whether a point of the picture lies in the part.
    fn covers(&self, x: f64, y: f64) -> bool {
        let (half_w, half_h) = (self.width / 2.0, self.height / 2.0);
        let (dx, dy) = (x - self.left - half_w, y - self.top - half_h);
        let (a, b) = (dx.abs(), dy.abs());
        match self.form {
            Form::Diamond => a + b <= half_w,
            Form::Corners([ul, ur, lr, ll]) => {
                let r = match (dx > 0.0, dy > 0.0) {
                    (false, false) => ul,
                    (true, false) => ur,
                    (true, true) => lr,
                    (false, true) => ll,
                };
                let past = |away: f64, half: f64| (away - (half - r)).max(0.0);
                // In the rectangle, and in a corner not beyond its curve.
                let out = past(a, half_w).hypot(past(b, half_h));
                a <= half_w && b <= half_h && out <= r + f64::EPSILON
            }
        }
    }

    /// The outline as SVG path commands.
    fn path(&self) -> String {
        let (x, y) = (self.left, self.top);
        let (right, low) = (x + self.width, y + self.height);
        let Form::Corners([ul, ur, lr, ll]) = self.form else {
            let h = short(self.width / 2.0);
            return format!("M{} {}l{h} {h}-{h} {h}-{h}-{h}z", short(x + h), short(y));
        };
        let start = format!("M{} {}", short(x + ul), short(y));
        let sides = [
            side('H', right - ur, ur, (right, y + ur)),
            side('V', low - lr, lr, (right - lr, low)),
            side('H', x + ll, ll, (x, low - ll)),
            side('V', y + ul, ul, (x + ul, y)),
        ];
        start + &sides.concat() + "z"
    }
}

/// At most three decimals.
fn short(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// A line to `end`, and around the corner with radius `r` to `next`.
fn side(line: char, end: f64, r: f64, next: (f64, f64)) -> String {
    let straight = format!("{line}{}", short(end));
    if r <= 0.0 {
        return straight;
    }
    let (r, x, y) = (short(r), short(next.0), short(next.1));
    format!("{straight}A{r} {r} 0 0 1 {x} {y}")
}

/// A finished design, ready to be written at any size.
#[derive(Clone, Debug, PartialEq)]
pub struct Artwork {
    pub(super) width: f64,
    pub(super) height: f64,
    pub(super) paper: Rgb,
    /// Later parts lie on earlier ones.
    pub(super) parts: Vec<Part>,
}

/// Points looked at in each pixel, along each side, for smooth edges.
const POINTS: u32 = 4;

impl Artwork {
    /// The height that belongs to a width.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive
    pub fn height_for(&self, width: u32) -> u32 {
        (f64::from(width) * self.height / self.width).round() as u32
    }

    /// The width along one side in modules: a scanner needs two pixels for
    /// each.
    #[must_use]
    pub fn modules_wide(&self) -> f64 {
        self.width
    }

    /// The picture as SVG, `width` pixels wide.
    #[must_use]
    pub fn to_svg(&self, width: u32) -> String {
        let hex = |[r, g, b]: Rgb| format!("#{r:02x}{g:02x}{b:02x}");
        let (w, h) = (self.width, (self.height * 1000.0).round() / 1000.0);
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{}\" \
             viewBox=\"0 0 {w} {h}\"><path fill=\"{}\" d=\"M0 0h{w}v{h}H0z\"/>",
            self.height_for(width),
            hex(self.paper)
        );
        for same in self.parts.chunk_by(|a, b| a.colour == b.colour) {
            let _ = write!(svg, "<path fill=\"{}\" d=\"", hex(same[0].colour));
            svg.extend(same.iter().map(Part::path));
            svg.push_str("\"/>");
        }
        svg + "</svg>"
    }

    /// The picture as pixels, `width` wide.
    #[must_use]
    pub fn to_image(&self, width: u32) -> RgbaImage {
        let opaque = |[r, g, b]: Rgb| Rgba([r, g, b, 255]);
        let height = self.height_for(width);
        let mut picture = ImageBuffer::from_pixel(width, height, opaque(self.paper));
        let scale = f64::from(width) / self.width;
        for part in &self.parts {
            paint(&mut picture, part, scale);
        }
        picture
    }

    /// The picture as PNG, `width` pixels wide.
    ///
    /// # Errors
    ///
    /// Returns an [`image::ImageError`] when `width` is 0.
    pub fn to_png_bytes(&self, width: u32) -> Result<Vec<u8>, ImageError> {
        let mut bytes = Cursor::new(Vec::new());
        self.to_image(width)
            .write_to(&mut bytes, ImageFormat::Png)?;
        Ok(bytes.into_inner())
    }
}

/// Lays one part over the picture.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive
fn paint(picture: &mut RgbaImage, part: &Part, scale: f64) {
    let range = |from: f64, size: f64, most: u32| {
        let end = ((from + size) * scale).ceil() as u32;
        (from * scale) as u32..end.min(most)
    };
    let step = |p: u32, i: u32| (f64::from(p) + (f64::from(i) + 0.5) / f64::from(POINTS)) / scale;
    for y in range(part.top, part.height, picture.height()) {
        for x in range(part.left, part.width, picture.width()) {
            let points = (0..POINTS * POINTS)
                .filter(|i| part.covers(step(x, i % POINTS), step(y, i / POINTS)))
                .count() as u32;
            mix(&mut picture.get_pixel_mut(x, y).0, part.colour, points);
        }
    }
}

/// Lays a colour over a pixel, as strongly as the points it covers.
#[allow(clippy::cast_possible_truncation)] // a mean of two bytes
fn mix(pixel: &mut [u8; 4], colour: Rgb, points: u32) {
    let all = POINTS * POINTS;
    for (under, over) in pixel.iter_mut().zip(colour) {
        let sum = u32::from(*under) * (all - points) + u32::from(over) * points;
        *under = (sum / all) as u8;
    }
}
