// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The Beonux b as a code: not a code on a letter, the letter is the code.
//!
//! The bowl of the b is the whole code, and its hole is a hole of the code:
//! every module in it is light, and no error correction is spent on it. The
//! code stands on its head, so that its one corner without an eye is where
//! the stem leaves the bowl. Only the stem is ornament.

use super::brush::{holds, speckled, Brush, Cells, PHI};
use super::paint::Artwork;
use super::{caption, Design, DesignError, Rgb};
use crate::code::hollow::{self, Wish};
use crate::{Color, EcLevel, QRCode, QrCode};

/// The width of the strokes: that of an eye.
const STROKE: usize = 7;
/// The version: its strokes have about the weight of the mark, and it is the
/// largest whose error correction is one block, which leaves the most room.
const VERSION: u8 = 5;
/// The width of that version.
const WIDTH: usize = 37;
/// How far the stem stands above the bowl: the width over φ², as in the mark.
const STEM: usize = 14;
/// The light modules around the letter.
const MARGIN: usize = 4;
/// How far the hole is round: its side over φ³, about as in the mark.
const ROUND: f64 = 23.0 / (PHI * PHI * PHI);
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
const ENDS: [(usize, usize); 6] = [(28, 0), (0, 28), (28, 36), (8, 36), (36, 8), (36, 28)];

/// Whether a module is dark in the code standing on its head.
fn is_dark(code: &QrCode, (x, y): (usize, usize)) -> bool {
    code[(WIDTH - 1 - x, WIDTH - 1 - y)] == Color::Dark
}

/// The light modules in the strokes. One at the end of a stroke is left out:
/// the end is round there, and the paper shows.
fn light(code: &QrCode) -> Cells {
    let far = WIDTH - 8;
    // The eyes, and the small square where stem, stroke and bowl meet.
    let marks = [((far, 0), 8), ((0, far), 8), ((far, far), 8), ((5, 5), 3)];
    let marked = |cell| marks.iter().any(|(at, side)| holds(*at, *side, cell));
    let stroke = |(x, y): (usize, usize)| wish(x, y) != Wish::Light;
    (0..WIDTH * WIDTH)
        .map(|i| (i % WIDTH, i / WIDTH))
        .filter(|cell| stroke(*cell) && !is_dark(code, *cell))
        .filter(|cell| !marked(*cell) && !ENDS.contains(cell))
        .collect()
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

    let bowl = light(&hollow).into_iter();
    let mut cells = ornament();
    cells.extend(bowl.map(|(x, y)| (MARGIN + x, MARGIN + STEM + y)));
    brush.modules(&cells, design.pattern(code.shape), palette.paper);

    let place = |x: usize, y: usize| ((MARGIN + x) as f64, top + y as f64);
    brush.small_eye(place(5, 5), palette);
    let far = WIDTH - STROKE;
    for ((x, y), outer) in [((far, 0), 1), ((0, far), 3), ((far, far), 2)] {
        brush.eye(place(x, y), outer, palette);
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
        let far = width - STROKE;
        let eyes = [(far, 0), (0, far), (far, far)];
        eyes.into_iter()
            .filter(|at| holds(*at, STROKE, (x, y)))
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
        let (width, picture) = (code.width(), art.to_image(45 * 11));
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
        let long = QRCode::from_string("just over 18 letters".to_string());
        assert_eq!(draw(&long, &Design::default()), Err(DesignError::LongText));
    }
}
