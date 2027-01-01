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

/// How far a line is round, in modules: where it ends, outside of a bend, and
/// inside of one. Twice as much looked softer, and a strict reader then lost
/// a third of the noisy pictures it could read: a single module was a disc.
const END: f64 = 0.25;
const TURN: f64 = (PHI - 1.0) / 2.0;
const HOLLOW: f64 = 0.5 / (PHI * PHI * PHI);
/// The same for an eye, seen from outside. Strict scanners, and the camera of
/// an iPhone, take the place of a code from these corners.
const RIM: f64 = 0.25;

/// A module by column and row.
pub(super) type Cell = (usize, usize);

/// Modules by column and row, none of them in the first of either.
pub(super) type Cells = BTreeSet<Cell>;

/// The neighbours of a module, clockwise from the left. Corner `i` of the
/// module, clockwise from the upper left, lies between neighbours `i` and
/// `i + 1`.
pub(super) const NEAR: [(isize, isize); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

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
            let at = (cell.0 as f64, cell.1 as f64);
            match shape {
                ModuleShape::RoundedSquare => self.knot(cell, cells, colour),
                ModuleShape::Square => self.lay(at, (1.0, 1.0), [0.0; 4], colour),
                ModuleShape::Circle => self.lay(at, (1.0, 1.0), [0.5; 4], colour),
                ModuleShape::Diamond => self.put(at, (1.0, 1.0), Form::Diamond, colour),
            }
        }
    }

    /// One module of a line, as wide as the module itself. It is round where
    /// the line ends and where it bends, on the outside and on the inside.
    fn knot(&mut self, cell: Cell, cells: &Cells, colour: Rgb) {
        let lit = NEAR.map(|step| cells.contains(&beside(cell, step)));
        let at = (cell.0 as f64, cell.1 as f64);
        let corners = [0, 1, 2, 3].map(|i| radius(lit, i));
        self.lay(at, (1.0, 1.0), corners, colour);
        for (i, step) in NEAR.into_iter().enumerate() {
            let next = (i + 1) % 4;
            let across = beside(beside(cell, step), NEAR[next]);
            if lit[i] && lit[next] && !cells.contains(&across) {
                self.hollow(at, i, colour);
            }
        }
    }

    /// The inside of a bend, beyond corner `i` of the module at a place.
    fn hollow(&mut self, (left, top): (f64, f64), i: usize, colour: Rgb) {
        let x = if i == 0 || i == 3 { -HOLLOW } else { 1.0 };
        let y = if i < 2 { -HOLLOW } else { 1.0 };
        self.fillet((left + x, top + y), HOLLOW, (i + 2) % 4, colour);
    }

    /// One of the three eyes: its rim has corners, and inside it is round, with
    /// a radius of the side over φ².
    pub(super) fn eye(&mut self, (left, top): (f64, f64), palette: &Palette) {
        let (ink, paper) = (palette.eyes, palette.paper);
        self.lay((left, top), (7.0, 7.0), [RIM; 4], ink);
        for (inset, side, colour) in [(1.0, 5.0, paper), (2.0, 3.0, ink)] {
            let corners = [side / (PHI * PHI); 4];
            self.lay((left + inset, top + inset), (side, side), corners, colour);
        }
    }

    /// The light ring that an eye needs where ink surrounds it. It reaches a
    /// little over light modules beside it, so that no line of ink is left.
    pub(super) fn clearing(&mut self, at: (f64, f64), paper: Rgb) {
        self.lay((at.0 - 1.1, at.1 - 1.1), (9.2, 9.2), [RIM; 4], paper);
    }

    /// The light ring and the middle of a small square, half as round as discs.
    pub(super) fn small_eye(&mut self, at: (f64, f64), palette: &Palette) {
        self.lay(at, (3.0, 3.0), [0.75; 4], palette.paper);
        self.lay(
            (at.0 + 1.0, at.1 + 1.0),
            (1.0, 1.0),
            [0.25; 4],
            palette.eyes,
        );
    }
}

/// The module one step away.
pub(super) fn beside((x, y): (usize, usize), (dx, dy): (isize, isize)) -> (usize, usize) {
    (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy))
}

/// How far corner `i` of a module is round, by which neighbours are `lit`.
fn radius(lit: [bool; 4], i: usize) -> f64 {
    let [here, next, across, before] = [0, 1, 2, 3].map(|step| lit[(i + step) % 4]);
    match (here || next, across && before) {
        (true, _) => 0.0,
        (false, true) => TURN,
        (false, false) => END,
    }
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
