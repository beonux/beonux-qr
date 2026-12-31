// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The style of Beonux: light modules that flow through solid ink, and round
//! eyes. Every width and every curve comes from the golden ratio.

use super::paint::{Form, Part, Shape};
use super::{Palette, Rgb};
use crate::ModuleShape;
use std::collections::BTreeSet;

/// The golden ratio.
pub(super) const PHI: f64 = 1.618_033_988_749_895;
/// The width of a line, in modules. What is left between two is `LINE²`.
const LINE: f64 = PHI - 1.0;

/// Modules by column and row, none of them in the first of either.
pub(super) type Cells = BTreeSet<(usize, usize)>;

/// The neighbours of a module, clockwise from the left. Corner `i` of the
/// module, clockwise from the upper left, lies between neighbours `i` and
/// `i + 1`.
const NEAR: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

/// Collects the parts of a picture.
#[derive(Default)]
pub(super) struct Brush {
    pub(super) parts: Vec<Part>,
}

#[allow(clippy::cast_precision_loss)] // below a thousand
impl Brush {
    /// A rectangle at a place, with its size and the radii of its corners.
    pub(super) fn lay(&mut self, at: (f64, f64), size: (f64, f64), corners: [f64; 4], colour: Rgb) {
        self.put(at, size, Form::Corners(corners), colour);
    }

    fn put(&mut self, at: (f64, f64), size: (f64, f64), form: Form, colour: Rgb) {
        self.parts.push(Part {
            left: at.0,
            top: at.1,
            width: size.0,
            height: size.1,
            form,
            colour,
        });
    }

    /// A figure of any outline.
    pub(super) fn fill(&mut self, shape: Shape, size: (f64, f64), at: (f64, f64), colour: Rgb) {
        self.put(at, size, Form::Shape(shape), colour);
    }

    /// The hollow between two lines at a right angle: a square of `side`
    /// without the disc around its corner opposite to `solid`.
    pub(super) fn fillet(&mut self, at: (f64, f64), side: f64, solid: usize, colour: Rgb) {
        self.put(at, (side, side), Form::Fillet(solid), colour);
    }

    /// The modules of a code, in one of four patterns.
    pub(super) fn modules(&mut self, cells: &Cells, shape: ModuleShape, colour: Rgb) {
        for &cell in cells {
            let (x, y) = (cell.0 as f64, cell.1 as f64);
            let (gap, line) = ((1.0 - LINE) / 2.0, (LINE, LINE));
            match shape {
                ModuleShape::RoundedSquare => self.knot(cell, cells, colour),
                ModuleShape::Square => self.lay((x, y), (1.0, 1.0), [0.0; 4], colour),
                ModuleShape::Circle => {
                    self.lay((x + gap, y + gap), line, [LINE / 2.0; 4], colour);
                }
                ModuleShape::Diamond => self.put((x, y), (1.0, 1.0), Form::Diamond, colour),
            }
        }
    }

    /// One module of a line, with arms to its neighbours. Where the line ends
    /// it is round, and where it bends it follows a quarter of a circle.
    fn knot(&mut self, cell: (usize, usize), cells: &Cells, colour: Rgb) {
        let lit = NEAR.map(|step| cells.contains(&beside(cell, step)));
        let gap = (1.0 - LINE) / 2.0;
        let at = (cell.0 as f64 + gap, cell.1 as f64 + gap);
        self.lay(
            at,
            (LINE, LINE),
            [0, 1, 2, 3].map(|i| radius(lit, i)),
            colour,
        );
        self.arms(at, lit, colour);
        for (i, step) in NEAR.into_iter().enumerate() {
            let next = (i + 1) % 4;
            if lit[i] && lit[next] {
                let across = beside(beside(cell, step), NEAR[next]);
                self.inner_corner(at, i, cells.contains(&across), colour);
            }
        }
    }

    /// What joins a module to those at its right and below it.
    fn arms(&mut self, (left, top): (f64, f64), lit: [bool; 4], colour: Rgb) {
        let gap = 1.0 - LINE;
        if lit[2] {
            self.lay((left + LINE, top), (gap, LINE), [0.0; 4], colour);
        }
        if lit[3] {
            self.lay((left, top + LINE), (LINE, gap), [0.0; 4], colour);
        }
    }

    /// What lies between two arms: a curve, or, among four modules in a
    /// square, all of it.
    fn inner_corner(&mut self, (left, top): (f64, f64), i: usize, full: bool, colour: Rgb) {
        if !full {
            let x = if i == 0 || i == 3 { -LINE } else { LINE };
            let y = if i < 2 { -LINE } else { LINE };
            self.fillet((left + x, top + y), LINE, (i + 2) % 4, colour);
        } else if i == 2 {
            let gap = 1.0 - LINE;
            self.lay((left + LINE, top + LINE), (gap, gap), [0.0; 4], colour);
        }
    }

    /// One of the three eyes. Its corners have a radius of its side over φ²,
    /// and the one at the outside of the code over φ: together, one side.
    pub(super) fn eye(&mut self, at: (f64, f64), outer: usize, palette: &Palette) {
        let rings = [
            (0.0, palette.eyes),
            (1.0, palette.paper),
            (2.0, palette.eyes),
        ];
        for (inset, colour) in rings {
            let side = 7.0 - 2.0 * inset;
            let at = (at.0 + inset, at.1 + inset);
            self.lay(at, (side, side), eye_corners(side, outer), colour);
        }
    }

    /// The light ring that an eye needs where ink surrounds it.
    pub(super) fn clearing(&mut self, at: (f64, f64), outer: usize, paper: Rgb) {
        let corners = eye_corners(7.0, outer).map(|r| r + 1.0);
        self.lay((at.0 - 1.0, at.1 - 1.0), (9.0, 9.0), corners, paper);
    }

    /// The light ring and the middle of a small square, as discs.
    pub(super) fn small_eye(&mut self, at: (f64, f64), palette: &Palette) {
        self.lay(at, (3.0, 3.0), [1.5; 4], palette.paper);
        self.lay((at.0 + 1.0, at.1 + 1.0), (1.0, 1.0), [0.5; 4], palette.eyes);
    }
}

/// The module one step away.
fn beside((x, y): (usize, usize), (dx, dy): (isize, isize)) -> (usize, usize) {
    (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy))
}

/// How far corner `i` of a module is round, by which neighbours are `lit`.
fn radius(lit: [bool; 4], i: usize) -> f64 {
    let [here, next, across, before] = [0, 1, 2, 3].map(|step| lit[(i + step) % 4]);
    match (here || next, across && before) {
        (true, _) => 0.0,
        (false, true) => LINE,
        (false, false) => LINE / 2.0,
    }
}

fn eye_corners(side: f64, outer: usize) -> [f64; 4] {
    let mut corners = [side / (PHI * PHI); 4];
    corners[outer] = side / PHI;
    corners
}

/// Whether a module that means nothing is light: about half are, and the same
/// ones each time.
#[allow(clippy::cast_possible_truncation)] // below a thousand
pub(super) fn speckled(x: usize, y: usize) -> bool {
    let mixed = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0xC2B2_AE3D);
    (mixed ^ (mixed >> 13)) & 1 == 1
}

/// Whether a square of `side` modules at `from` holds a module.
pub(super) fn holds(from: (usize, usize), side: usize, (x, y): (usize, usize)) -> bool {
    let along = |from: usize, p: usize| (from..from + side).contains(&p);
    along(from.0, x) && along(from.1, y)
}
