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
    /// A square with corners of this radius; half the side makes a disc.
    Round(f64),
    /// A square on its corner.
    Diamond,
}

/// One thing to draw, in modules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Part {
    pub left: f64,
    pub top: f64,
    pub side: f64,
    pub form: Form,
    pub colour: Rgb,
}

impl Part {
    /// Whether a point of the picture lies in the part.
    fn covers(&self, x: f64, y: f64) -> bool {
        let half = self.side / 2.0;
        let (a, b) = ((x - self.left - half).abs(), (y - self.top - half).abs());
        match self.form {
            Form::Diamond => a + b <= half,
            Form::Round(r) => {
                let past = |away: f64| (away - (half - r)).max(0.0);
                // In the square, and in a corner not farther out than its curve.
                a.max(b) <= half && past(a).hypot(past(b)) <= r + f64::EPSILON
            }
        }
    }

    /// The outline as SVG path commands, with at most three decimals.
    fn path(&self) -> String {
        let n = |value: f64| (value * 1000.0).round() / 1000.0;
        let (x, y, s) = (n(self.left), n(self.top), n(self.side));
        match self.form {
            Form::Diamond => {
                let h = n(self.side / 2.0);
                format!("M{} {y}l{h} {h}-{h} {h}-{h}-{h}z", n(x + h))
            }
            Form::Round(r) if r <= 0.0 => format!("M{x} {y}h{s}v{s}h-{s}z"),
            Form::Round(r) => {
                let (r, l) = (n(r), n(self.side - 2.0 * r));
                format!(
                    "M{} {y}h{l}a{r} {r} 0 0 1 {r} {r}v{l}a{r} {r} 0 0 1-{r} {r}h-{l}\
                     a{r} {r} 0 0 1-{r}-{r}v-{l}a{r} {r} 0 0 1 {r}-{r}z",
                    n(x + r)
                )
            }
        }
    }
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
    let range = |from: f64, most: u32| {
        let end = ((from + part.side) * scale).ceil() as u32;
        (from * scale) as u32..end.min(most)
    };
    let step = |p: u32, i: u32| (f64::from(p) + (f64::from(i) + 0.5) / f64::from(POINTS)) / scale;
    for y in range(part.top, picture.height()) {
        for x in range(part.left, picture.width()) {
            let points = (0..POINTS * POINTS)
                .filter(|i| part.covers(step(x, i % POINTS), step(y, i / POINTS)))
                .count() as u32;
            let pixel = &mut picture.get_pixel_mut(x, y).0;
            for (under, over) in pixel.iter_mut().zip(part.colour) {
                let all = POINTS * POINTS;
                let mixed = u32::from(*under) * (all - points) + u32::from(over) * points;
                *under = (mixed / all) as u8;
            }
        }
    }
}
