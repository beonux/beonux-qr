// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From modules to an SVG picture, one unit for each module.

use crate::render::{full_width, CORNER, QUIET};
use crate::{Color, ModuleShape, QRCode, QrCode};
use std::fmt::Write as _;

/// The runs of `true` in a row: where each begins, and its length.
fn runs(row: &[bool]) -> Vec<(usize, usize)> {
    let mut start = 0;
    let mut found = Vec::new();
    for run in row.chunk_by(|a, b| a == b) {
        if run[0] {
            found.push((start, run.len()));
        }
        start += run.len();
    }
    found
}

/// The dark modules drawn as whole squares, each run along a row as one
/// rectangle of a single path: small, and without hairlines in between.
fn squares(code: &QrCode, solid: impl Fn(usize, usize) -> bool) -> String {
    let mut path = String::new();
    for y in 0..code.width() {
        let dark = |x| code[(x, y)] == Color::Dark && solid(x, y);
        let row: Vec<bool> = (0..code.width()).map(dark).collect();
        for (x, run) in runs(&row) {
            let _ = write!(path, "M{} {}h{run}v1h-{run}z", x + QUIET, y + QUIET);
        }
    }
    path
}

/// One module that is not a square, at column `x` and row `y`.
fn module(shape: ModuleShape, x: usize, y: usize) -> String {
    match shape {
        ModuleShape::Circle => format!("<circle cx=\"{x}.5\" cy=\"{y}.5\" r=\".5\"/>"),
        ModuleShape::Diamond => format!("<path d=\"M{x}.5 {y}l.5 .5-.5 .5-.5-.5z\"/>"),
        ModuleShape::Square | ModuleShape::RoundedSquare => format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\" rx=\"{CORNER}\" ry=\"{CORNER}\"/>"
        ),
    }
}

/// The dark modules outside the finder patterns, in `shape`.
fn shaped(code: &QrCode, shape: ModuleShape) -> String {
    let width = code.width();
    (0..width * width)
        .map(|i| (i % width, i / width))
        .filter(|&(x, y)| code[(x, y)] == Color::Dark && !code.in_eye(x, y))
        .map(|(x, y)| module(shape, x + QUIET, y + QUIET))
        .collect()
}

/// A name that a screen reader says, safe inside an SVG.
pub(crate) fn title(words: &str) -> String {
    let mut safe = String::new();
    for letter in words.chars() {
        match letter {
            '&' => safe.push_str("&amp;"),
            '<' => safe.push_str("&lt;"),
            '>' => safe.push_str("&gt;"),
            // XML forbids most of these, even when they are escaped.
            '\u{FFFE}' | '\u{FFFF}' => {}
            letter if letter.is_control() => safe.push(' '),
            letter => safe.push(letter),
        }
    }
    format!("<title>{safe}</title>")
}

/// Bytes as the text that a `data:` address takes (RFC 4648, section 4).
pub(crate) fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let byte = |i: usize| three.get(i).map_or(0, |b| usize::from(*b));
        let all = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            let letter = char::from(LETTERS[all >> (18 - 6 * i) & 63]);
            text.push(if i <= three.len() { letter } else { '=' });
        }
    }
    text
}

impl QRCode {
    /// Converts the `QRCode` to an SVG image, `width` pixels wide and high,
    /// with the quiet zone. A screen reader says "QR code": the picture never
    /// names its text, which may be a password.
    ///
    /// # Panics
    ///
    /// When the data does not fit in a QR code. Check with
    /// [`try_to_qrcode`](Self::try_to_qrcode).
    ///
    /// ```
    /// use qrc::QRCode;
    ///
    /// let svg = QRCode::from_string("https://qrclib.com".to_string()).to_svg(256);
    /// assert!(svg.contains("viewBox=\"0 0 33 33\""), "25 modules and 4 on each side");
    /// ```
    #[must_use]
    pub fn to_svg(&self, width: u32) -> String {
        let code = self.to_qrcode();
        let side = full_width(&code);
        let (path, rest) = if self.shape == ModuleShape::Square {
            (squares(&code, |_, _| true), String::new())
        } else {
            let finder = |x, y| code.in_eye(x, y);
            (squares(&code, finder), shaped(&code, self.shape))
        };
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{width}\" \
             viewBox=\"0 0 {side} {side}\" role=\"img\">{}<path fill=\"#fff\" d=\"M0 0h{side}v{side}H0z\"/>\
             <path shape-rendering=\"crispEdges\" d=\"{path}\"/>{rest}</svg>",
            title("QR code")
        )
    }
}
