// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The Beonux b as a code: not a code on a letter, the letter is the code.
//!
//! The bowl of the b is the whole code, and its hole is a hole of the code:
//! every module in it is light, and no error correction is spent on it. The
//! code stands on its head, so that its one corner without an eye is where
//! the stem leaves the bowl. Only the stem is ornament.

use super::brush::{beside, holds, speckled, Brush, Cell, Cells, NEAR, PHI};
use super::paint::Artwork;
use super::{caption, Design, DesignError, Rgb};
use crate::code::hollow::{self, Wish};
use crate::{Color, EcLevel, QRCode, QrCode};

/// The width of an eye.
const EYE: usize = 7;
/// The width of the strokes. The hole is then a quarter of the code. With 39%,
/// at version 5 and strokes of 7, `rqrr` read no letter with a shadow across
/// it, and reads all of these. An iPhone read both (`docs/CAMERAS.md`).
const STROKE: usize = 8;
/// The version: its strokes come nearest to the weight of the mark.
const VERSION: u8 = 4;
/// The width of that version.
const WIDTH: usize = 33;
/// How far the stem stands above the bowl: the width over φ², as in the mark.
const STEM: usize = 13;
/// The light modules around the letter.
const MARGIN: usize = 4;
/// How far the hole is round: its side over φ³, about as in the mark.
const ROUND: f64 = 17.0 / (PHI * PHI * PHI);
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

/// Where the strokes end beside an eye: the module in the corner.
const ENDS: [(usize, usize); 6] = [(24, 0), (0, 24), (24, 32), (8, 32), (32, 8), (32, 24)];

/// Whether a module is dark in the code standing on its head.
fn is_dark(code: &QrCode, (x, y): (usize, usize)) -> bool {
    code[(WIDTH - 1 - x, WIDTH - 1 - y)] == Color::Dark
}

/// The light modules in the strokes. One at the end of a stroke is left out:
/// the end is round there, and the paper shows.
fn light(code: &QrCode) -> Cells {
    // The eyes, and the small square where stem, stroke and bowl meet.
    let marked = |cell| in_eye(cell) || holds((5, 5), 3, cell);
    let stroke = |(x, y): (usize, usize)| wish(x, y) != Wish::Light;
    (0..WIDTH * WIDTH)
        .map(|i| (i % WIDTH, i / WIDTH))
        .filter(|cell| stroke(*cell) && !is_dark(code, *cell))
        .filter(|cell| !marked(*cell) && !ENDS.contains(cell))
        .collect()
}

/// Whether a module lies in the eight by eight of an eye and its light line.
fn in_eye(cell: Cell) -> bool {
    let far = WIDTH - 8;
    let eyes = [(far, 0), (0, far), (far, far)];
    eyes.into_iter().any(|at| holds(at, 8, cell))
}

/// Whether the paper begins at a module: outside of the bowl, in its hole
/// where the edge is straight, or beside an eye. The stem is ink.
fn is_paper((x, y): Cell) -> bool {
    if x.max(y) >= WIDTH {
        return y < WIDTH || x >= STROKE;
    }
    let straight = STROKE + 6..WIDTH - STROKE - 6;
    let in_hole = straight.contains(&x) || straight.contains(&y);
    in_eye((x, y)) || in_hole && wish(x, y) == Wish::Light
}

/// Opens the edge where two light modules lie along it: without this, a fine
/// line of ink stays between them and the paper.
#[allow(clippy::cast_precision_loss)] // below a hundred
fn open_edges(brush: &mut Brush, lit: &Cells, (left, top): (f64, f64), paper: Rgb) {
    let at_edge = |cell, out| lit.contains(&cell) && is_paper(beside(cell, out));
    // From the middle of a module to the next, and a tenth of a module over
    // the edge on both sides.
    for (side, (right, down)) in NEAR.into_iter().enumerate() {
        let along = [(0, 1), (1, 0)][side % 2];
        let size = [(0.2, 1.0), (1.0, 0.2)][side % 2];
        let middle = (right as f64 * 0.5 + 0.5, down as f64 * 0.5 + 0.5);
        let start = [(-0.1, 0.0), (0.0, -0.1)][side % 2];
        let open = |cell: &&Cell| at_edge(**cell, (right, down));
        for &(x, y) in lit.iter().filter(open) {
            if at_edge(beside((x, y), along), (right, down)) {
                let x = left + x as f64 + middle.0 + start.0;
                let y = top + y as f64 + middle.1 + start.1;
                brush.lay((x, y), size, [0.0; 4], paper);
            }
        }
    }
}

/// Light modules in the stem that go on in the pattern of the code, up to
/// where it is round. They mean nothing.
fn ornament() -> Cells {
    let all = (3..STEM).flat_map(|y| (1..STROKE - 1).map(move |x| (x, y)));
    all.filter(|&(x, y)| speckled(x, y))
        .map(|(x, y)| (MARGIN + x, MARGIN + y))
        .collect()
}

/// The ink of the bowl without its three eyes, from its upper left corner.
#[allow(clippy::cast_precision_loss)] // below a hundred
fn strokes(brush: &mut Brush, code: &QrCode, (left, top): (f64, f64), ink: Rgb) {
    let n = WIDTH as f64;
    // Rounder where the module in the corner is light: it is outside then.
    let [a, b, c, d, e, f] = ENDS.map(|cell| if is_dark(code, cell) { 1.5 } else { 2.0 });
    let main = (n - 8.0, n - 8.0);
    brush.lay((left, top), main, [0.0, a, 0.0, b], ink);
    let low = (left + 8.0, top + n - 9.0);
    brush.lay(low, (n - 16.0, 9.0), [0.0, 0.0, c, d], ink);
    let right = (left + n - 9.0, top + 8.0);
    brush.lay(right, (9.0, n - 16.0), [0.0, e, f, 0.0], ink);
}

/// The ink of the letter without its eyes, and its hole. `top` is the height
/// of the bowl in the picture.
#[allow(clippy::cast_precision_loss)] // below a hundred
fn letter(brush: &mut Brush, code: &QrCode, top: f64, (ink, paper): (Rgb, Rgb)) {
    let (s, left) = (STROKE as f64, MARGIN as f64);
    let arch = [s / 2.0, s / 2.0, 0.0, 0.0];
    brush.lay((left, left), (s, top - left + s), arch, ink);
    strokes(brush, code, (left, top), ink);
    let shoulder = s / (PHI * PHI * PHI);
    brush.fillet((left + s, top - shoulder), shoulder, 3, ink);
    let hole = WIDTH as f64 - 2.0 * s;
    brush.lay((left + s, top + s), (hole, hole), [ROUND; 4], paper);
}

/// Draws the letter that is the code of `text`.
#[allow(clippy::cast_precision_loss)] // below a hundred
pub(super) fn draw(code: &QRCode, design: &Design) -> Result<Artwork, DesignError> {
    let hollow = hollow_code(&code.data)?;
    let palette = &design.palette;
    let top = (MARGIN + STEM) as f64;
    let mut brush = Brush::default();
    letter(&mut brush, &hollow, top, (palette.ink, palette.paper));

    let bowl = light(&hollow);
    open_edges(&mut brush, &bowl, (MARGIN as f64, top), palette.paper);
    let mut cells = ornament();
    cells.extend(
        bowl.into_iter()
            .map(|(x, y)| (MARGIN + x, MARGIN + STEM + y)),
    );
    brush.modules(&cells, design.pattern(code.shape), palette.paper);

    let place = |x: usize, y: usize| ((MARGIN + x) as f64, top + y as f64);
    brush.small_eye(place(5, 5), palette);
    let far = WIDTH - EYE;
    for (x, y) in [(far, 0), (0, far), (far, far)] {
        brush.eye(place(x, y), palette);
    }
    let below = top + (WIDTH + MARGIN) as f64;
    let (words, room) = caption(design, WIDTH, MARGIN as f64, below - 2.0)?;
    brush.parts.extend(words);
    Ok(Artwork {
        width: (WIDTH + 2 * MARGIN) as f64,
        height: below + (room - 1.0).max(0.0),
        paper: palette.paper,
        clear: design.transparent,
        title: design.title(),
        logo: None,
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
        let far = width - EYE;
        let eyes = [(far, 0), (0, far), (far, far)];
        eyes.into_iter()
            .filter(|at| holds(*at, EYE, (x, y)))
            .any(|(left, top)| x != left + 3 && y != top + 3)
    }

    /// The letter of an address in `width` pixels, and its light modules.
    fn picture(width: u32) -> (image::RgbaImage, Cells) {
        let text = "https://beonux.com";
        let code = QRCode::from_string(text.to_string());
        let art = draw(&code, &Design::default()).unwrap();
        let hollow = hollow_code(text.as_bytes()).unwrap();
        (art.to_image(width), light(&hollow))
    }

    /// Lines of 0.6 of a module left more than half of a light module dark, and
    /// discs a fifth.
    #[test]
    fn a_camera_sees_most_of_each_light_module() {
        let (picture, lit) = picture(41 * 11);
        for (x, y) in lit {
            let start = |p: usize| u32::try_from(p * 11).unwrap();
            let (left, top) = (start(MARGIN + x), start(MARGIN + STEM + y));
            let pixels = (0..121).map(|i| (left + i % 11, top + i / 11));
            let seen: u32 = pixels.map(|at| u32::from(picture[at][0])).sum();
            assert!(seen > 121 * 255 * 9 / 10, "{x}, {y}: {seen}");
        }
    }

    /// Two light modules at the edge are open to the paper beside them, also
    /// where the edge lies between two pixels, as it does at this width.
    #[test]
    fn no_line_of_ink_closes_the_edge_of_the_letter() {
        let (picture, lit) = picture(457);
        let pixel = |p: usize| u32::try_from(p * 457 / 41).unwrap();
        let open = |x: usize, y: usize| lit.contains(&(x, y)) && lit.contains(&(x, y + 1));
        // The right edge of the letter, then both sides of the hole.
        let far = WIDTH - STROKE;
        let edges = [
            (WIDTH - 1, WIDTH, 9..23),
            (STROKE - 1, STROKE, 14..18),
            (far, far, 14..18),
        ];
        let mut looked = 0;
        for (x, edge, rows) in edges {
            for y in rows.filter(|y| open(x, *y)) {
                let (edge, row) = (pixel(MARGIN + edge), pixel(MARGIN + STEM + y + 1));
                let seen = (edge - 1..edge + 2).map(|column| picture[(column, row)][0]);
                assert!(seen.min() > Some(250), "{x}, {y}");
                looked += 1;
            }
        }
        assert!(looked > 2, "{looked}");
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
        let (width, picture) = (code.width(), art.to_image(41 * 11));
        let top = picture.height() as usize / 11 - MARGIN - width;
        for i in 0..width * width {
            let (x, y) = (i % width, i / width);
            if in_round_eye((x, y), width) {
                continue;
            }
            let at = |p: usize| u32::try_from(p * 11 + 5).unwrap();
            let dark = picture.get_pixel(at(MARGIN + x), at(top + y))[0] < 128;
            let expected = code[(width - 1 - x, width - 1 - y)] == Color::Dark;
            assert_eq!(dark, expected, "{x}, {y}");
        }
        design.caption = "é".to_string();
        let refused = draw(&QRCode::from_string(text.to_string()), &design);
        assert_eq!(refused, Err(DesignError::Letter('é')));
        let long = QRCode::from_string("just over 21 letters..".to_string());
        assert_eq!(draw(&long, &Design::default()), Err(DesignError::LongText));
    }
}
