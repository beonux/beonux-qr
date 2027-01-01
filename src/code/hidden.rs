// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What something laid over a code costs, counted and not guessed.

use super::{ecc, place, EcLevel};

/// A rectangle of modules: its left and upper edge, its width and height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Field {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
}

impl Field {
    /// A field in the middle of a code.
    pub(crate) fn amid(side: usize, (width, height): (usize, usize)) -> Self {
        Field {
            left: (side - width) / 2,
            top: (side - height) / 2,
            width,
            height,
        }
    }

    pub(crate) fn holds(&self, (x, y): (usize, usize)) -> bool {
        let along = |from: usize, length: usize, p: usize| (from..from + length).contains(&p);
        along(self.left, self.width, x) && along(self.top, self.height, y)
    }
}

/// The codewords of each block that have a module in the field.
fn touched(version: u8, level: EcLevel, field: Field) -> Vec<usize> {
    let width = place::width(version);
    let fixed = place::Grid::new(version, &[]).fixed;
    let places = place::path(width).filter(|i| !fixed[*i]);
    let places: Vec<(usize, usize)> = places.map(|i| (i % width, i / width)).collect();
    let owners = ecc::owners(version, level);
    let mut count = vec![0; owners.iter().max().map_or(0, |last| last + 1)];
    for (word, owner) in places.chunks(8).zip(owners) {
        count[owner] += usize::from(word.iter().any(|at| field.holds(*at)));
    }
    count
}

/// Whether a code can lose every module in the field and still repair as much
/// damage again in each of its blocks.
pub(crate) fn can_lose(version: u8, level: EcLevel, field: Field) -> bool {
    let most = ecc::repairs(version, level) / 2;
    touched(version, level, field)
        .iter()
        .all(|count| *count <= most)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::{read, QrCode};
    use crate::Color;

    #[test]
    fn the_count_is_that_of_a_code_with_the_field_taken_away() {
        let levels = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];
        let pairs = (1..=40).flat_map(|version| levels.map(|level| (version, level)));
        for (version, level) in pairs {
            let side = place::width(version);
            let field = Field::amid(side, (side / 5, side / 7));
            let data = [b'x'; 7];
            let wishes = crate::Wishes {
                least_version: version,
                mask: Some(0),
                ..Default::default()
            };
            let code = QrCode::with(&data, level, &wishes).unwrap();
            assert_eq!(code.version(), version);
            let whole = read::words(&code, 0);
            // Turn each module of the field: every word it touches changes.
            let mut hurt = code.clone();
            for y in 0..side {
                for x in (0..side).filter(|x| field.holds((*x, y))) {
                    let dark = code[(x, y)] == Color::Dark;
                    hurt.modules[y * side + x] = if dark { Color::Light } else { Color::Dark };
                }
            }
            let changed = read::words(&hurt, 0)
                .iter()
                .zip(&whole)
                .filter(|(a, b)| a != b)
                .count();
            let counted: usize = touched(version, level, field).iter().sum();
            assert_eq!(counted, changed, "{version}");
        }
    }

    #[test]
    fn a_field_may_take_half_of_what_is_repaired_and_no_more() {
        // Version 1 at level H repairs 8 words in its one block.
        let lose = |size| can_lose(1, EcLevel::H, Field::amid(21, size));
        let touches = |size| touched(1, EcLevel::H, Field::amid(21, size))[0];
        let sizes = [(1, 1), (3, 3), (5, 5), (7, 7), (9, 9)];
        for size in sizes {
            assert_eq!(lose(size), touches(size) <= 4, "{size:?}");
        }
        assert!(lose((1, 1)) && !lose((9, 9)));
    }
}
