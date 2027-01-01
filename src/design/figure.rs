// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A figure of solid ink with the code flowing through it.
//!
//! The light modules of the code go on, without meaning, up to the edge of the
//! figure. A scanner finds the code by its eyes, each in a light ring.

use super::brush::{holds, speckled, Brush, Cells};
use super::paint::{Artwork, Shape};
use super::{caption, Design, DesignError};
use crate::{Color, QRCode, QrCode};
use std::ops::Range;

/// The light modules around the figure.
const MARGIN: usize = 3;

/// Points around the middle of a module that must lie in the figure for it to
/// be light: steps down, each with how far it reaches to both sides.
const REACH: [(f64, f64); 5] = [(-1.3, 0.0), (-0.9, 0.9), (0.0, 1.3), (0.9, 0.9), (1.3, 0.0)];

/// Where everything stands, in modules.
struct Plan {
    /// The width of the figure.
    width: usize,
    height: f64,
    /// The upper left corner of the code in the picture.
    corner: (usize, usize),
}

impl Plan {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )] // positive, and below a thousand
    fn new(design: &Design, side: usize) -> Self {
        let place = design.outline.place();
        let mut width = (side as f64 / place.side).ceil() as usize;
        // The same on both sides of the code.
        width += (width - side) % 2;
        let top = (place.middle * width as f64 - side as f64 / 2.0).round() as usize;
        Plan {
            width,
            height: place.height * width as f64,
            corner: (MARGIN + (width - side) / 2, MARGIN + top),
        }
    }
}

/// The three eyes of a code by their place and the corner that is outside.
fn eyes(side: usize) -> [((usize, usize), usize); 3] {
    [((0, 0), 0), ((side - 7, 0), 1), ((0, side - 7), 3)]
}

/// Whether a module lies in the light ring of an eye, or in the eye.
fn ringed(plan: &Plan, side: usize, cell: (usize, usize)) -> bool {
    let (left, top) = plan.corner;
    let ring = |((x, y), _)| holds((left + x - 1, top + y - 1), 9, cell);
    eyes(side).into_iter().any(ring)
}

/// The light modules of the code, without what is drawn by itself.
fn light(code: &QrCode, plan: &Plan) -> Cells {
    let side = code.width();
    let small = code.small_squares();
    let apart = |cell| small.iter().any(|(x, y)| holds((x - 1, y - 1), 3, cell));
    (0..side * side)
        .map(|i| (i % side, i / side))
        .filter(|cell| code[*cell] == Color::Light && !apart(*cell))
        .map(|(x, y)| (plan.corner.0 + x, plan.corner.1 + y))
        .filter(|cell| !ringed(plan, side, *cell))
        .collect()
}

/// The columns in the row `y` where a module lies well inside the figure.
#[allow(clippy::cast_precision_loss)] // below a thousand
fn inside(shape: &Shape, y: usize, columns: Range<usize>) -> impl Iterator<Item = usize> {
    let rows = REACH.map(|(down, reach)| (shape.spans(y as f64 + 0.5 + down), reach));
    columns.filter(move |x| {
        let middle = *x as f64 + 0.5;
        rows.iter().all(|(spans, reach)| {
            let (from, to) = (middle - reach, middle + reach);
            spans.iter().any(|span| span.0 <= from && to <= span.1)
        })
    })
}

/// Light modules around the code that mean nothing.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive
fn around(plan: &Plan, side: usize, shape: &Shape) -> Cells {
    let taken = |cell| holds(plan.corner, side, cell) || ringed(plan, side, cell);
    let rows = MARGIN..MARGIN + plan.height.ceil() as usize;
    let columns = MARGIN..MARGIN + plan.width;
    let row = |y: usize| inside(shape, y, columns.clone()).map(move |x| (x, y));
    rows.flat_map(row)
        .filter(|&(x, y)| speckled(x, y) && !taken((x, y)))
        .collect()
}

/// Draws the figure of a design with the code in it.
#[allow(clippy::cast_precision_loss)] // below a thousand
pub(super) fn draw(code: &QRCode, design: &Design) -> Result<Artwork, DesignError> {
    let grid = code.try_to_qrcode().map_err(DesignError::Code)?;
    let (side, palette) = (grid.width(), &design.palette);
    let plan = Plan::new(design, side);
    let unit = plan.width as f64;
    let margin = MARGIN as f64;
    let shape = Shape::new(design.outline.curve(), (margin, margin), unit);
    let mut cells = light(&grid, &plan);
    cells.extend(around(&plan, side, &shape));

    let mut brush = Brush::default();
    brush.fill(shape, (unit, plan.height), (margin, margin), palette.ink);
    brush.modules(&cells, design.pattern(code.shape), palette.paper);
    let place = |x: usize, y: usize| ((plan.corner.0 + x) as f64, (plan.corner.1 + y) as f64);
    for (x, y) in grid.small_squares() {
        brush.small_eye(place(x - 1, y - 1), palette);
    }
    for ((x, y), outer) in eyes(side) {
        brush.clearing(place(x, y), outer, palette.paper);
        brush.eye(place(x, y), outer, palette);
    }
    let below = plan.height + 2.0 * margin;
    let (words, room) = caption(design, plan.width, margin, below - 2.0)?;
    brush.parts.extend(words);
    Ok(Artwork {
        width: unit + 2.0 * margin,
        height: below + (room - 1.0).max(0.0),
        paper: palette.paper,
        clear: design.transparent,
        title: design.title(),
        logo: None,
        parts: brush.parts,
    })
}
