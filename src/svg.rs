// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From modules to an SVG picture, one unit for each module.

use crate::render::{full_width, in_finder, CORNER, QUIET};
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
        .filter(|&(x, y)| code[(x, y)] == Color::Dark && !in_finder(x, y, width))
        .map(|(x, y)| module(shape, x + QUIET, y + QUIET))
        .collect()
}

impl QRCode {
    /// Converts the `QRCode` to an SVG image, `width` pixels wide and high,
    /// with the quiet zone.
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
            let finder = |x, y| in_finder(x, y, code.width());
            (squares(&code, finder), shaped(&code, self.shape))
        };
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{width}\" \
             viewBox=\"0 0 {side} {side}\"><path fill=\"#fff\" d=\"M0 0h{side}v{side}H0z\"/>\
             <path shape-rendering=\"crispEdges\" d=\"{path}\"/>{rest}</svg>"
        )
    }
}
