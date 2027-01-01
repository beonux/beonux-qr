// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The grid: fixed patterns first, then the codewords in between.

use super::step::step;

/// Modules along one side of a version.
pub(super) fn width(version: u8) -> usize {
    17 + 4 * usize::from(version)
}

/// Centres of the alignment patterns, along either axis.
fn centres(version: u8) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let v = usize::from(version);
    let count = v / 7 + 2;
    let step = match version {
        32 => 26,
        _ => (v * 4 + count * 2 + 1) / (count * 2 - 2) * 2,
    };
    let last = width(version) - 7;
    let mut found: Vec<usize> = (0..count - 1).map(|i| last - i * step).collect();
    found.push(6);
    found.reverse();
    found
}

/// The middles of the small squares: every pair of centres, except where a
/// finder pattern is.
pub(super) fn small_squares(version: u8) -> Vec<(usize, usize)> {
    let centres = centres(version);
    let last = centres.last().copied().unwrap_or(0);
    let finder = |at: &(usize, usize)| [(6, 6), (6, last), (last, 6)].contains(at);
    let row = |y: usize| centres.iter().map(move |x| (*x, y));
    let all = centres.iter().flat_map(|y| row(*y));
    all.filter(|at| !finder(at)).collect()
}

/// Codewords a version holds, data and error correction together.
pub(super) fn words(version: u8) -> usize {
    let v = usize::from(version);
    let mut modules = (16 * v + 128) * v + 64;
    if v >= 2 {
        let count = v / 7 + 2;
        modules -= (25 * count - 10) * count - 55;
    }
    if v >= 7 {
        modules -= 36;
    }
    modules / 8
}

/// The modules before masking.
#[derive(Clone)]
pub(super) struct Grid {
    pub(super) width: usize,
    /// Dark modules, row by row.
    pub(super) dark: Vec<bool>,
    /// Modules that are not data: a mask leaves them alone.
    pub(super) fixed: Vec<bool>,
}

impl Grid {
    pub(super) fn new(version: u8, words: &[u8]) -> Self {
        let mut grid = Grid::empty(width(version));
        let far = grid.width - 7;
        grid.timing(6);
        for (left, top) in [(0, 0), (far, 0), (0, far)] {
            grid.finder(left, top);
        }
        for (cx, cy) in small_squares(version) {
            grid.small_square(cx, cy);
        }
        grid.version(version);
        grid.format(0);
        grid.fill(words);
        grid
    }

    pub(super) fn empty(width: usize) -> Self {
        Grid {
            width,
            dark: vec![false; width * width],
            fixed: vec![false; width * width],
        }
    }

    pub(super) fn set(&mut self, x: usize, y: usize, dark: bool) {
        let i = y * self.width + x;
        self.dark[i] = dark;
        self.fixed[i] = true;
    }

    /// The dotted lines in the column and in the row `at`.
    pub(super) fn timing(&mut self, at: usize) {
        for i in 0..self.width {
            self.set(at, i, i % 2 == 0);
            self.set(i, at, i % 2 == 0);
        }
    }

    /// A large square with the light line around it.
    pub(super) fn finder(&mut self, left: usize, top: usize) {
        for y in top.saturating_sub(1)..(top + 8).min(self.width) {
            for x in left.saturating_sub(1)..(left + 8).min(self.width) {
                let ring = x.abs_diff(left + 3).max(y.abs_diff(top + 3));
                self.set(x, y, ring != 2 && ring != 4);
            }
        }
    }

    fn small_square(&mut self, cx: usize, cy: usize) {
        for y in cy - 2..=cy + 2 {
            for x in cx - 2..=cx + 2 {
                self.set(x, y, x.abs_diff(cx).max(y.abs_diff(cy)) != 1);
            }
        }
    }

    /// The version, twice, from version 7 on.
    fn version(&mut self, version: u8) {
        if version < 7 {
            return;
        }
        let bits = checked(u32::from(version), 12, 0x1F25);
        for i in 0..18 {
            let (a, b) = (self.width - 11 + i % 3, i / 3);
            let dark = bits >> i & 1 == 1;
            self.set(a, b, dark);
            self.set(b, a, dark);
        }
    }

    /// Level and mask, twice, and the module that is always dark. `format`
    /// is the level's two bits and the mask's three.
    pub(super) fn format(&mut self, format: u32) {
        for (x, y, dark) in format_modules(format, self.width) {
            self.set(x, y, dark);
        }
    }

    /// Writes bits into the modules of a path that are not fixed.
    pub(super) fn lay(
        &mut self,
        path: impl Iterator<Item = usize>,
        bits: impl Iterator<Item = bool>,
    ) {
        let fixed = &self.fixed;
        for (i, bit) in path.filter(|i| !fixed[*i]).zip(bits) {
            self.dark[i] = bit;
        }
    }

    /// Writes the codewords into everything that is not fixed.
    fn fill(&mut self, words: &[u8]) {
        let bits = words
            .iter()
            .flat_map(|w| (0..8).rev().map(move |i| w >> i & 1 == 1));
        self.lay(path(self.width), bits);
    }
}

/// Column, row and colour of the modules that [`Grid::format`] sets.
pub(super) fn format_modules(
    format: u32,
    width: usize,
) -> impl Iterator<Item = (usize, usize, bool)> {
    let bits = checked(format, 10, 0x537) ^ 0x5412;
    let places = (0..15).flat_map(move |i| {
        let dark = bits >> i & 1 == 1;
        format_places(i, width).map(|(x, y)| (x, y, dark))
    });
    places.chain([(8, width - 8, true)])
}

/// The two places of format bit `i`: around the upper left finder pattern,
/// and beside the other two.
pub(super) fn format_places(i: usize, width: usize) -> [(usize, usize); 2] {
    let around = match i {
        0..=5 => (8, i),
        6 | 7 => (8, i + 1),
        8 => (7, 8),
        _ => (14 - i, 8),
    };
    let beside = match i {
        0..=7 => (width - 1 - i, 8),
        _ => (8, width + i - 15),
    };
    [around, beside]
}

/// All modules in the order the codewords take: columns two wide, from the
/// lower right corner, up and down in turn. The upright timing pattern has a
/// column of its own and is left out.
pub(super) fn path(width: usize) -> impl Iterator<Item = usize> {
    let columns = (7..width).rev().step_by(2).chain([5, 3, 1]);
    columns.enumerate().flat_map(move |(turn, right)| {
        (0..width).flat_map(move |step| {
            let up = turn % 2 == 0;
            let y = if up { width - 1 - step } else { step };
            [y * width + right, y * width + right - 1]
        })
    })
}

/// `value` followed by `count` check bits: the rest after division by `poly`.
pub(super) fn checked(value: u32, count: u32, poly: u32) -> u32 {
    let rest = (0..count).fold(value, |rest, _| step(rest, count - 1, poly));
    value << count | rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_bits_are_those_of_the_standard() {
        assert_eq!(checked(7, 12, 0x1F25), 0b00_0111_1100_1001_0100);
        assert_eq!(checked(0b00101, 10, 0x537) ^ 0x5412, 0b100_0000_1100_1110);
    }

    /// The proofs in Lean are about these codes, so they must be the same.
    #[test]
    fn the_proofs_speak_of_these_codes() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/proofs/QrcProofs/Codes.lean");
        let lean = std::fs::read_to_string(path).unwrap();
        let written = |name: &str| -> Vec<u32> {
            let start = format!("def {name} : List Nat := [");
            let (_, list) = lean.split_once(&start).unwrap();
            let (list, _) = list.split_once(']').unwrap();
            let number = |n: &str| u32::from_str_radix(n.trim().trim_start_matches("0x"), 16);
            list.split(',').map(|n| number(n).unwrap()).collect()
        };
        let formats: Vec<u32> = (0..32).map(|f| checked(f, 10, 0x537) ^ 0x5412).collect();
        let versions: Vec<u32> = (7..=40).map(|v| checked(v, 12, 0x1F25)).collect();
        assert_eq!(written("formats"), formats);
        assert_eq!(written("versions"), versions);
        let micro = format!("(0x5412 ^^^ 0x{:04X})", crate::code::micro::MASK);
        assert!(lean.contains(&micro), "the mask of Micro QR codes");
    }

    #[test]
    fn small_squares_are_where_the_standard_says() {
        assert!(centres(1).is_empty());
        assert_eq!(centres(2), [6, 18]);
        assert_eq!(centres(7), [6, 22, 38]);
        assert_eq!(centres(32), [6, 34, 60, 86, 112, 138]);
        assert_eq!(centres(36), [6, 24, 50, 76, 102, 128, 154]);
        assert_eq!(centres(40), [6, 30, 58, 86, 114, 142, 170]);
    }

    #[test]
    fn the_codewords_fill_what_is_not_fixed() {
        for version in 1..=40 {
            let grid = Grid::new(version, &[]);
            let free = grid.fixed.iter().filter(|f| !**f).count();
            assert_eq!(free / 8, words(version), "version {version}");
        }
    }
}
