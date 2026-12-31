// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The Beonux b as a code: not a code on a letter, the letter is the code.
//!
//! The bowl of the b is the whole code, and its hole is a hole of the code:
//! every module in it is light, and no error correction is spent on it. The
//! code stands on its head, so that its one corner without an eye is where
//! the stem leaves the bowl. Only the stem is ornament.

use super::paint::{Artwork, Form, Part};
use super::{caption, speckled, Design, DesignError, Rgb};
use crate::code::hollow::{self, Wish};
use crate::{Color, EcLevel, ModuleShape, QRCode, QrCode};
use std::collections::BTreeSet;

/// The width of the strokes: that of an eye.
const STROKE: usize = 7;
/// The version: its strokes have about the weight of the mark, and it is the
/// largest whose error correction is one block, which leaves the most room.
const VERSION: u8 = 5;
/// The width of that version.
const WIDTH: usize = 37;
/// The light modules around the letter.
const MARGIN: usize = 4;
/// How far the inside of the bowl is round, as in the mark.
const ROUND: f64 = 5.4;
/// How far the ring of an eye, the light in it and its middle are round at the
/// outside of the letter: as far as phones still find the eye. The mark is a
/// little rounder.
const EYE: [f64; 3] = [5.0, 4.0, 2.0];
/// How far every other corner of an eye is round.
const CORNER: f64 = 0.3;
/// The width of the light lines in the strokes.
const LINE: f64 = 0.72;

type Cells = BTreeSet<(usize, usize)>;

/// What the letter asks of the module in column `x` and row `y`.
#[allow(clippy::cast_precision_loss)] // below a hundred
fn wish(x: usize, y: usize) -> Wish {
    let end = WIDTH - STROKE;
    let inside = |p: usize| (STROKE..end).contains(&p);
    if !inside(x) || !inside(y) {
        return Wish::Any;
    }
    // How far the middle of the module lies in the rounding of a corner.
    let into = |p: usize| ROUND - 0.5 - (p - STROKE).min(end - 1 - p) as f64;
    if into(x).max(0.0).hypot(into(y).max(0.0)) > ROUND {
        Wish::Dark
    } else {
        Wish::Light
    }
}

/// A web address with its scheme and host in capitals. It leads to the same
/// place (RFC 3986, 6.2.2.1), and capitals take less room in a code.
fn capitals(text: &[u8]) -> Option<Vec<u8>> {
    let start = text.windows(3).position(|w| w == b"://")? + 3;
    let host = text[start..].iter().position(|b| b"/?#@".contains(b));
    let end = host.map_or(text.len(), |length| start + length);
    if !text.starts_with(b"http") || text.get(end) == Some(&b'@') {
        return None;
    }
    let mut text = text.to_vec();
    text[..end].make_ascii_uppercase();
    Some(text)
}

/// The code of `text` with the hole of the letter.
fn hollow_code(text: &[u8]) -> Result<QrCode, DesignError> {
    for text in [Some(text.to_vec()), capitals(text)].iter().flatten() {
        if let Ok(Some(code)) = hollow::encode(text, VERSION, EcLevel::L, wish) {
            return Ok(code);
        }
    }
    Err(DesignError::LongText)
}

/// Collects parts in one coordinate system: the corner of the bowl is at
/// column [`MARGIN`], below the stem.
struct Brush {
    parts: Vec<Part>,
    top: f64,
}

#[allow(clippy::cast_precision_loss)] // below a hundred
impl Brush {
    fn lay(&mut self, at: (f64, f64), size: (f64, f64), corners: [f64; 4], colour: Rgb) {
        self.parts.push(Part {
            left: at.0 + MARGIN as f64,
            top: at.1 + self.top,
            width: size.0,
            height: size.1,
            form: Form::Corners(corners),
            colour,
        });
    }

    /// Modules as lines that flow into their neighbours, or as dots.
    fn lines(&mut self, cells: &Cells, shape: ModuleShape, colour: Rgb) {
        let round = if shape == ModuleShape::Square {
            0.0
        } else {
            LINE / 2.0
        };
        let gap = (1.0 - LINE) / 2.0;
        let bars = if shape == ModuleShape::Circle {
            cells.iter().map(|cell| (*cell, (1, 1))).collect()
        } else {
            bars(cells)
        };
        for ((x, y), (w, h)) in bars {
            let size = (w as f64 - 2.0 * gap, h as f64 - 2.0 * gap);
            self.lay((x as f64 + gap, y as f64 + gap), size, [round; 4], colour);
        }
        if shape != ModuleShape::Circle {
            for (x, y) in crossings(cells) {
                self.lay(
                    (x as f64 + 0.5, y as f64 + 0.5),
                    (1.0, 1.0),
                    [0.0; 4],
                    colour,
                );
            }
        }
    }

    /// Squares in one another, each `1` module smaller on every side. The
    /// `outer` corner, if any, follows the letter.
    fn eye(&mut self, at: (usize, usize), side: usize, outer: Option<usize>, colours: &[Rgb]) {
        for (inset, colour) in colours.iter().enumerate() {
            let i = inset as f64;
            let at = (at.0 as f64 + i, at.1 as f64 + i);
            let side = side as f64 - 2.0 * i;
            let mut corners = [CORNER; 4];
            if let Some(outer) = outer {
                corners[outer] = EYE[inset];
            }
            self.lay(at, (side, side), corners, *colour);
        }
    }
}

/// The cells as bars, each with its place and its size: every row and every
/// column of two and more, and what stands alone.
fn bars(cells: &Cells) -> Vec<((usize, usize), (usize, usize))> {
    let wide = |cell| (cell, (run(cell, (1, 0), cells), 1));
    let high = |cell| (cell, (1, run(cell, (0, 1), cells)));
    let all = cells.iter().copied();
    let mut found: Vec<_> = all.clone().map(wide).chain(all.map(high)).collect();
    found.retain(|(_, (w, h))| w * h > 1);
    let alone = |cell: &&(usize, usize)| !found.iter().any(|(at, size)| holds(*at, *size, **cell));
    let alone: Vec<_> = cells.iter().filter(alone).map(|c| (*c, (1, 1))).collect();
    found.extend(alone);
    found
}

/// How many cells follow one another from `cell` on, or 0 when the row began
/// before it.
fn run((x, y): (usize, usize), (dx, dy): (usize, usize), cells: &Cells) -> usize {
    let before = x.checked_sub(dx).zip(y.checked_sub(dy));
    if before.is_some_and(|cell| cells.contains(&cell)) {
        return 0;
    }
    let there = |n: &usize| cells.contains(&(x + n * dx, y + n * dy));
    (0..).take_while(there).count()
}

/// Whether a bar covers a cell.
fn holds(at: (usize, usize), size: (usize, usize), cell: (usize, usize)) -> bool {
    let along = |from: usize, length: usize, p: usize| (from..from + length).contains(&p);
    along(at.0, size.0, cell.0) && along(at.1, size.1, cell.1)
}

/// Cells that make a square with three others: without them a speck would
/// stay between the four.
fn crossings(cells: &Cells) -> impl Iterator<Item = (usize, usize)> + '_ {
    let next = |(x, y): (usize, usize)| [(x + 1, y), (x, y + 1), (x + 1, y + 1)];
    let full = move |cell: &(usize, usize)| next(*cell).iter().all(|c| cells.contains(c));
    cells.iter().copied().filter(full)
}

/// The light modules in the strokes, from the code standing on its head.
fn light(code: &QrCode) -> Cells {
    let width = code.width();
    let far = width - 8;
    // The eyes, and the small square where stem, stroke and bowl meet.
    let marks = [((far, 0), 8), ((0, far), 8), ((far, far), 8), ((4, 4), 5)];
    let marked = |cell| {
        marks
            .iter()
            .any(|(at, side)| holds(*at, (*side, *side), cell))
    };
    let is_light = |(x, y): (usize, usize)| code[(width - 1 - x, width - 1 - y)] == Color::Light;
    let stroke = |(x, y): (usize, usize)| wish(x, y) != Wish::Light;
    let all = (0..width * width).map(|i| (i % width, i / width));
    all.filter(|&cell| stroke(cell) && is_light(cell) && !marked(cell))
        .collect()
}

/// The ink of the bowl without its three eyes, and its hole.
#[allow(clippy::cast_precision_loss)] // below a hundred
fn bowl(brush: &mut Brush, width: usize, ink: Rgb, paper: Rgb) {
    let (n, s) = (width as f64, STROKE as f64);
    brush.lay((0.0, 0.0), (n - 8.0, n - 8.0), [0.0; 4], ink);
    brush.lay((8.0, n - 9.0), (n - 16.0, 9.0), [0.0; 4], ink);
    brush.lay((n - 9.0, 8.0), (9.0, n - 16.0), [0.0; 4], ink);
    let hole = n - 2.0 * s;
    brush.lay((s, s), (hole, hole), [ROUND; 4], paper);
}

/// The small square and the three eyes, round at the outside of the letter.
fn marks(brush: &mut Brush, width: usize, design: &Design) {
    let (eyes, paper) = (design.palette.eyes, design.palette.paper);
    brush.eye((5, 5), 3, None, &[paper, eyes]);
    let far = width - STROKE;
    for (at, outer) in [((far, 0), 1), ((0, far), 3), ((far, far), 2)] {
        brush.eye(at, STROKE, Some(outer), &[eyes, paper, eyes]);
    }
}

/// The stem, with light modules that go on in the pattern of the code up to
/// where it is round. They mean nothing.
#[allow(clippy::cast_precision_loss)] // below a hundred
fn stem(brush: &mut Brush, height: usize, shape: ModuleShape, ink: Rgb, paper: Rgb) {
    let (s, bowl) = (STROKE as f64, brush.top);
    brush.top = MARGIN as f64;
    let round = [s / 2.0, s / 2.0, 0.0, 0.0];
    brush.lay((0.0, 0.0), (s, height as f64 + s / 2.0), round, ink);
    let cells = (3..height).flat_map(|y| (1..STROKE - 1).map(move |x| (x, y)));
    let cells: Cells = cells.filter(|&(x, y)| speckled(x, y)).collect();
    brush.lines(&cells, shape, paper);
    brush.top = bowl;
}

/// Draws the letter that is the code of `text`.
#[allow(clippy::cast_precision_loss)] // below a hundred
pub(super) fn draw(code: &QRCode, design: &Design) -> Result<Artwork, DesignError> {
    let hollow = hollow_code(&code.data)?;
    let (ink, paper) = (design.palette.ink, design.palette.paper);
    let width = hollow.width();
    // The stem of the mark is 6 high above a bowl of 15.5.
    let height = width * 12 / 31;
    let mut brush = Brush {
        parts: Vec::new(),
        top: (MARGIN + height) as f64,
    };
    stem(&mut brush, height, code.shape, ink, paper);
    bowl(&mut brush, width, ink, paper);
    brush.lines(&light(&hollow), code.shape, paper);
    marks(&mut brush, width, design);

    let below = 2 * MARGIN + height + width;
    let (words, room) = caption(design, width, MARGIN, below - 2)?;
    brush.parts.extend(words);
    Ok(Artwork {
        width: (width + 2 * MARGIN) as f64,
        height: below as f64 + (room - 1.0).max(0.0),
        paper,
        parts: brush.parts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::read::read;

    #[test]
    fn only_the_scheme_and_the_host_become_capitals() {
        let capital = |text: &str| capitals(text.as_bytes()).map(|t| String::from_utf8(t).unwrap());
        assert_eq!(
            capital("https://a.de/Path?q=x").unwrap(),
            "HTTPS://A.DE/Path?q=x"
        );
        assert_eq!(capital("http://a.de").unwrap(), "HTTP://A.DE");
        for text in ["a.de", "ftp://a.de", "https://me@a.de"] {
            assert_eq!(capital(text), None);
        }
    }

    /// Whether a cell lies in an eye, but not on the lines through its middle.
    fn in_round_eye((x, y): (usize, usize), width: usize) -> bool {
        let far = width - STROKE;
        let eyes = [(far, 0), (0, far), (far, far)];
        eyes.into_iter()
            .filter(|at| holds(*at, (STROKE, STROKE), (x, y)))
            .any(|(left, top)| x != left + 3 && y != top + 3)
    }

    /// Every module of the picture is that of the code, which reads back. Of
    /// the eyes, whose corners are round, it is the lines that scanners seek.
    #[test]
    fn the_picture_of_the_letter_is_its_code() {
        let text = "https://beonux.com";
        let code = hollow_code(text.as_bytes()).unwrap();
        assert_eq!(read(&code).0, text.as_bytes());
        let mut design = Design::default();
        let art = draw(&QRCode::from_string(text.to_string()), &design).unwrap();
        let (width, picture) = (code.width(), art.to_image(45 * 10));
        let top = picture.height() as usize / 10 - MARGIN - width;
        for i in 0..width * width {
            let (x, y) = (i % width, i / width);
            if in_round_eye((x, y), width) {
                continue;
            }
            let at = |p: usize| u32::try_from(p * 10 + 5).unwrap();
            let dark = picture.get_pixel(at(MARGIN + x), at(top + y))[0] < 128;
            let expected = code[(width - 1 - x, width - 1 - y)] == Color::Dark;
            assert_eq!(dark, expected, "{x}, {y}");
        }
        design.caption = "é".to_string();
        let refused = draw(&QRCode::from_string(text.to_string()), &design);
        assert_eq!(refused, Err(DesignError::Letter('é')));
        let long = QRCode::from_string("just over 18 letters".to_string());
        assert_eq!(draw(&long, &Design::default()), Err(DesignError::LongText));
    }
}
