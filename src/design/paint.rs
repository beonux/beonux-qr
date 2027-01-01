// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From a list of parts to an SVG or to pixels, so that both show the same.

use super::logo::{resized, Placed};
use super::Rgb;
use crate::svg;
use image::{ImageBuffer, ImageError, ImageFormat, Rgba, RgbaImage};
use std::fmt::Write as _;
use std::io::Cursor;

/// What a part looks like.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Form {
    /// A rectangle whose corners have these radii, clockwise from the upper
    /// left. Half the side of a square makes a disc.
    Corners([f64; 4]),
    /// A square on its corner.
    Diamond,
    /// A square without the disc around one of its corners. The number is that
    /// of the corner opposite, clockwise from the upper left.
    Fillet(usize),
    /// Any closed curve.
    Shape(Shape),
}

/// A closed curve, clockwise.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shape {
    pub(super) start: (f64, f64),
    pub(super) curves: Vec<[(f64, f64); 3]>,
    /// Points along it, near enough for a straight line from one to the next.
    edge: Vec<(f64, f64)>,
}

/// Points along each curve of a [`Shape`].
const STEPS: u32 = 48;

impl Shape {
    /// A curve one unit wide that begins in the middle above, at a place and
    /// as wide as `unit`.
    pub(super) fn new((top, curves): (f64, Vec<[f64; 6]>), at: (f64, f64), unit: f64) -> Self {
        let place = |x: f64, y: f64| (at.0 + x * unit, at.1 + y * unit);
        let start = place(0.5, top);
        let mut edge = vec![start];
        let mut placed = Vec::new();
        for curve in curves {
            let pair = |i: usize| place(curve[i], curve[i + 1]);
            let points = [edge[edge.len() - 1], pair(0), pair(2), pair(4)];
            edge.extend(walk(points));
            placed.push([1, 2, 3].map(|i: usize| points[i]));
        }
        Shape {
            start,
            curves: placed,
            edge,
        }
    }

    /// The stretches of a row that lie inside, from left to right.
    pub(super) fn spans(&self, y: f64) -> Vec<(f64, f64)> {
        let crossing = |pair: &[(f64, f64)]| {
            let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
            ((ay > y) != (by > y)).then_some(ax + (bx - ax) * (y - ay) / (by - ay))
        };
        let mut at: Vec<f64> = self.edge.windows(2).filter_map(crossing).collect();
        at.sort_by(f64::total_cmp);
        at.chunks_exact(2).map(|pair| (pair[0], pair[1])).collect()
    }

    fn path(&self) -> String {
        let mut path = format!("M{} {}", short(self.start.0), short(self.start.1));
        for curve in &self.curves {
            let points = curve.map(|(x, y)| format!("{} {}", short(x), short(y)));
            let _ = write!(path, "C{}", points.join(" "));
        }
        path + "z"
    }
}

/// Points along a curve with two ends and two points that pull it.
fn walk(points: [(f64, f64); 4]) -> impl Iterator<Item = (f64, f64)> {
    let (x, y) = (points.map(|p| p.0), points.map(|p| p.1));
    let steps = (1..=STEPS).map(|i| f64::from(i) / f64::from(STEPS));
    steps.map(move |t| (bent(x, t), bent(y, t)))
}

/// The point at `t` on a curve with two ends and two points that pull it.
fn bent([a, b, c, d]: [f64; 4], t: f64) -> f64 {
    let mix = |from: f64, to: f64| from + (to - from) * t;
    let (first, middle, last) = (mix(a, b), mix(b, c), mix(c, d));
    mix(mix(first, middle), mix(middle, last))
}

/// One thing to draw, in modules.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Part {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub form: Form,
    pub colour: Rgb,
}

/// How far a round corner stands back from the edge, `down` from its end.
fn set_back(radius: f64, down: f64) -> f64 {
    let into = (radius - down).max(0.0);
    radius - (radius * radius - into * into).sqrt()
}

impl Part {
    /// The stretches of a row that lie in the part.
    fn spans(&self, y: f64) -> Vec<(f64, f64)> {
        let (down, up) = (y - self.top, self.top + self.height - y);
        if down < 0.0 || up <= 0.0 {
            return Vec::new();
        }
        let (left, right) = match &self.form {
            Form::Shape(shape) => return shape.spans(y),
            Form::Diamond => [(down - up).abs() / 2.0; 2].into(),
            Form::Corners(radii) => round_off(*radii, down, up),
            Form::Fillet(solid) => hollow_out(*solid, self.width, down, up),
        };
        vec![(self.left + left, self.left + self.width - right)]
    }

    /// The outline as SVG path commands, clockwise.
    fn path(&self) -> String {
        let (x, y) = (self.left, self.top);
        let (right, low) = (x + self.width, y + self.height);
        let corners = [(x, y), (right, y), (right, low), (x, low)];
        match &self.form {
            Form::Shape(shape) => shape.path(),
            Form::Diamond => {
                let h = short(self.width / 2.0);
                format!("M{} {}l{h} {h}-{h} {h}-{h}-{h}z", short(x + h), short(y))
            }
            Form::Fillet(solid) => fillet_path(corners, *solid, self.width),
            Form::Corners(radii) => corners_path(corners, *radii),
        }
    }
}

/// How far a rectangle stands back at the left and at the right in a row that
/// is `down` from its top and `up` from its foot.
fn round_off([ul, ur, lr, ll]: [f64; 4], down: f64, up: f64) -> (f64, f64) {
    let back = |above: f64, below: f64| set_back(above, down).max(set_back(below, up));
    (back(ul, ll), back(ur, lr))
}

/// The same for a square of `side` that is there only around its corner
/// `solid`.
fn hollow_out(solid: usize, side: f64, down: f64, up: f64) -> (f64, f64) {
    let rest = side - set_back(side, if solid < 2 { down } else { up });
    if solid == 0 || solid == 3 {
        (0.0, rest)
    } else {
        (rest, 0.0)
    }
}

fn corners_path(corners: [(f64, f64); 4], [ul, ur, lr, ll]: [f64; 4]) -> String {
    let [(x, y), _, (right, low), _] = corners;
    let sides = [
        side('H', right - ur, ur, (right, y + ur)),
        side('V', low - lr, lr, (right - lr, low)),
        side('H', x + ll, ll, (x, low - ll)),
        side('V', y + ul, ul, (x + ul, y)),
    ];
    format!("M{} {}{}z", short(x + ul), short(y), sides.concat())
}

fn fillet_path(corners: [(f64, f64); 4], solid: usize, side: f64) -> String {
    let at = |i: usize| {
        let (x, y) = corners[(solid + i) % 4];
        format!("{} {}", short(x), short(y))
    };
    let r = short(side);
    format!("M{}L{}A{r} {r} 0 0 0 {}z", at(0), at(1), at(3))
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
    /// The paper is not painted.
    pub(super) clear: bool,
    /// What a screen reader says.
    pub(super) title: String,
    pub(super) logo: Option<Placed>,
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
             viewBox=\"0 0 {w} {h}\" role=\"img\">{}",
            self.height_for(width),
            svg::title(&self.title)
        );
        if !self.clear {
            let paper = hex(self.paper);
            let _ = write!(svg, "<path fill=\"{paper}\" d=\"M0 0h{w}v{h}H0z\"/>");
        }
        for same in self.parts.chunk_by(|a, b| a.colour == b.colour) {
            let _ = write!(svg, "<path fill=\"{}\" d=\"", hex(same[0].colour));
            svg.extend(same.iter().map(Part::path));
            svg.push_str("\"/>");
        }
        if let Some(logo) = &self.logo {
            svg += &embedded(logo);
        }
        svg + "</svg>"
    }

    /// The picture as pixels, `width` wide.
    #[must_use]
    pub fn to_image(&self, width: u32) -> RgbaImage {
        let [r, g, b] = self.paper;
        let ground = Rgba([r, g, b, if self.clear { 0 } else { 255 }]);
        let height = self.height_for(width);
        let mut picture = ImageBuffer::from_pixel(width, height, ground);
        let scale = f64::from(width) / self.width;
        for same in self.parts.chunk_by(|a, b| a.colour == b.colour) {
            paint(&mut picture, same, scale);
        }
        if let Some(logo) = &self.logo {
            lay(&mut picture, logo, scale);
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

/// Lays parts of one colour over the picture. What two of them share is laid
/// once, so that no seam shows where they meet.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive
fn paint(picture: &mut RgbaImage, parts: &[Part], scale: f64) {
    let (width, height) = picture.dimensions();
    let mut rows: Vec<Vec<&Part>> = vec![Vec::new(); height as usize];
    for part in parts {
        let end = ((part.top + part.height) * scale).ceil() as usize;
        let range = (part.top * scale) as usize..end.min(rows.len());
        rows[range].iter_mut().for_each(|row| row.push(part));
    }
    for (y, row) in (0..height).zip(rows).filter(|(_, row)| !row.is_empty()) {
        let points = covered(&row, y, width, scale);
        for (x, points) in (0..width).zip(points) {
            mix(
                &mut picture.get_pixel_mut(x, y).0,
                parts[0].colour,
                (points, POINTS * POINTS),
            );
        }
    }
}

/// How many points of each pixel in the row `y` lie in one of the parts.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive
fn covered(parts: &[&Part], y: u32, width: u32, scale: f64) -> Vec<u32> {
    let fine = scale * f64::from(POINTS);
    // The first point at or after a place in modules.
    let point = |at: f64| (at * fine - 0.5).ceil().max(0.0) as usize;
    let mut points = vec![0; width as usize];
    for i in 0..POINTS {
        let line = (f64::from(y * POINTS + i) + 0.5) / fine;
        let mut hit = vec![false; (width * POINTS) as usize];
        for (from, to) in parts.iter().flat_map(|part| part.spans(line)) {
            let to = point(to).min(hit.len());
            hit[point(from).min(to)..to].fill(true);
        }
        for (sum, pixel) in points.iter_mut().zip(hit.chunks(POINTS as usize)) {
            *sum += pixel.iter().map(|hit| u32::from(*hit)).sum::<u32>();
        }
    }
    points
}

/// Lays a colour over a pixel, as strongly as `part` of `all`.
#[allow(clippy::cast_possible_truncation)] // means of bytes
fn mix(pixel: &mut [u8; 4], colour: Rgb, (part, all): (u32, u32)) {
    let (over, under) = (part * 255, (all - part) * u32::from(pixel[3]));
    let sum = over + under;
    if sum == 0 {
        return;
    }
    for (below, above) in pixel.iter_mut().zip(colour) {
        *below = ((u32::from(*below) * under + u32::from(above) * over) / sum) as u8;
    }
    pixel[3] = (sum / all) as u8;
}

/// Lays a logo in its place.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive
fn lay(picture: &mut RgbaImage, logo: &Placed, scale: f64) {
    let pixels = |modules: f64| (modules * scale).round() as u32;
    let (left, top) = (pixels(logo.left), pixels(logo.top));
    let (width, height) = (pixels(logo.width).max(1), pixels(logo.height).max(1));
    for (x, y, pixel) in resized(&logo.pixels, width, height).enumerate_pixels() {
        let [r, g, b, a] = pixel.0;
        let under = picture.get_pixel_mut_checked(left + x, top + y);
        under
            .into_iter()
            .for_each(|under| mix(&mut under.0, [r, g, b], (u32::from(a), 255)));
    }
}

/// A logo inside an SVG, which then needs no other file.
fn embedded(logo: &Placed) -> String {
    let mut png = Cursor::new(Vec::new());
    // Nothing can fail: it has a width, and memory does not refuse bytes.
    let _ = logo.pixels.write_to(&mut png, ImageFormat::Png);
    format!(
        "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" \
         href=\"data:image/png;base64,{}\"/>",
        short(logo.left),
        short(logo.top),
        short(logo.width),
        short(logo.height),
        svg::base64(png.get_ref())
    )
}
