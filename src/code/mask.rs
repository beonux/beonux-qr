// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Masks: eight patterns laid over the data, of which the one with the
//! fewest places that disturb a scanner is kept (ISO/IEC 18004, 7.8).

use super::place::{format_modules, Grid};
use super::EcLevel;

/// Whether mask `mask` turns the module in column `x`, row `y`.
pub(super) const fn turns(mask: u32, x: usize, y: usize) -> bool {
    0 == match mask {
        0 => (x + y) % 2,
        1 => y % 2,
        2 => x % 3,
        3 => (x + y) % 3,
        4 => (x / 3 + y / 2) % 2,
        5 => x * y % 2 + x * y % 3,
        6 => (x * y % 2 + x * y % 3) % 2,
        _ => ((x + y) % 2 + x * y % 3) % 2,
    }
}

/// The two bits a level has in the format.
fn level_bits(level: EcLevel) -> u32 {
    match level {
        EcLevel::L => 1,
        EcLevel::M => 0,
        EcLevel::Q => 3,
        EcLevel::H => 2,
    }
}

/// The modules with mask `mask` on.
pub(super) fn masked(grid: &Grid, level: EcLevel, mask: u32) -> Vec<bool> {
    let mut grid = grid.clone();
    grid.format(level_bits(level) << 3 | mask);
    turn(&mut grid, mask);
    grid.dark
}

/// Turns what the mask turns, and leaves the fixed modules alone.
pub(super) fn turn(grid: &mut Grid, mask: u32) {
    let modules = grid.dark.iter_mut().zip(&grid.fixed).enumerate();
    for (i, (dark, _)) in modules.filter(|(_, (_, fixed))| !**fixed) {
        *dark ^= turns(mask, i % grid.width, i / grid.width);
    }
}

/// A row or a column with one bit for each module, the first one lowest.
/// Past the end it is light, like the paper around the code.
type Line = [u64; 3];

const LIGHT: Line = [0; 3];

/// What `f` makes of two lines, 64 modules at a time.
fn join(a: Line, b: Line, f: impl Fn(u64, u64) -> u64) -> Line {
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

/// The line with every module `by` places nearer to the start, 1 to 63.
fn back(a: Line, by: u32) -> Line {
    let next = [a[1], a[2], 0];
    join(a, next, |a, next| a >> by | next << (64 - by))
}

/// The line with every module `by` places further on, 1 to 63.
fn on(a: Line, by: u32) -> Line {
    let last = [0, a[0], a[1]];
    join(a, last, |a, last| a << by | last >> (64 - by))
}

fn count(a: Line) -> usize {
    a.iter().map(|part| part.count_ones() as usize).sum()
}

/// What each mask turns in the first twelve rows and columns. Every mask
/// begins again after twelve modules, both ways.
static TURNS: [[[Line; 12]; 2]; 8] = {
    let mut all = [[[LIGHT; 12]; 2]; 8];
    let mut i = 0;
    while i < 8 * 12 {
        let (mask, line) = (i / 12, i % 12);
        all[mask] = with_line(all[mask], mask as u32, line);
        i += 1;
    }
    all
};

/// The turns of a mask with one more row and one more column.
const fn with_line(mut both: [[Line; 12]; 2], mask: u32, line: usize) -> [[Line; 12]; 2] {
    let mut at = 0;
    while at < 177 {
        both[0][line][at / 64] |= (turns(mask, at, line) as u64) << (at % 64);
        both[1][line][at / 64] |= (turns(mask, line, at) as u64) << (at % 64);
        at += 1;
    }
    both
}

/// The same modules twice: by rows and by columns.
struct Lines {
    rows: Vec<Line>,
    columns: Vec<Line>,
}

impl Lines {
    fn new(modules: &[bool], width: usize) -> Self {
        let mut lines = Lines {
            rows: vec![LIGHT; width],
            columns: vec![LIGHT; width],
        };
        for (y, row) in modules.chunks(width).enumerate() {
            for (x, dark) in row.iter().enumerate() {
                lines.rows[y][x / 64] |= u64::from(*dark) << (x % 64);
                lines.columns[x][y / 64] |= u64::from(*dark) << (y % 64);
            }
        }
        lines
    }

    fn set(&mut self, x: usize, y: usize, dark: bool) {
        for (line, at) in [(&mut self.rows[y], x), (&mut self.columns[x], y)] {
            line[at / 64] &= !(1 << (at % 64));
            line[at / 64] |= u64::from(dark) << (at % 64);
        }
    }

    /// These modules with a mask on. It turns only the `free` ones, and so
    /// none past the edge.
    fn masked(&self, free: &Lines, mask: u32) -> Lines {
        let [rows, columns] = &TURNS[mask as usize];
        let turn = |dark: &[Line], free: &[Line], turns: &[Line; 12]| -> Vec<Line> {
            let turned = free.iter().zip(turns.iter().cycle());
            let turned = turned.map(|(free, turns)| join(*free, *turns, |f, t| f & t));
            let both = dark.iter().zip(turned);
            both.map(|(dark, turned)| join(*dark, turned, |d, t| d ^ t))
                .collect()
        };
        Lines {
            rows: turn(&self.rows, &free.rows, rows),
            columns: turn(&self.columns, &free.columns, columns),
        }
    }

    fn penalty(&self) -> usize {
        let width = self.rows.len();
        // Every module of a line but the last has a neighbour after it.
        let inner = core::array::from_fn(|part| {
            let bits = (width - 1).saturating_sub(part * 64).min(64);
            u64::MAX.checked_shr(64 - bits as u32).unwrap_or(0)
        });
        let all = self.rows.iter().chain(&self.columns);
        let lines: usize = all.map(|l| runs(*l, inner) + finders(*l) * 40).sum();
        let pairs = self.rows.iter().zip(&self.rows[1..]);
        let squares: usize = pairs.map(|(a, b)| squares(*a, *b, inner)).sum();
        let dark = self.rows.iter().map(|row| count(*row)).sum();
        lines + squares * 3 + balance(dark, width * width)
    }
}

/// The modules that look like the one after them.
fn same(a: Line, inner: Line) -> Line {
    let changes = join(a, back(a, 1), |a, next| a ^ next);
    join(changes, inner, |changes, inner| !changes & inner)
}

/// Three points for five modules of one colour in a row, and one for each
/// further one.
fn runs(a: Line, inner: Line) -> usize {
    let two = same(a, inner);
    let three = join(two, back(two, 1), |a, b| a & b);
    let five = join(three, back(three, 2), |a, b| a & b);
    let first = join(five, on(five, 1), |a, before| a & !before);
    count(five) + 2 * count(first)
}

/// How often something looks like a finder pattern: 1011101, with four light
/// modules before it or after it. With both it counts twice.
fn finders(a: Line) -> usize {
    let dark = |found, by| join(found, back(a, by), |found, a| found & a);
    let light = |found, line| join(found, line, |found, a| found & !a);
    let found = [2, 3, 4, 6].into_iter().fold(a, dark);
    let found = [1, 5]
        .into_iter()
        .fold(found, |f, by| light(f, back(a, by)));
    let after = (7..11).fold(found, |f, by| light(f, back(a, by)));
    let before = (1..5).fold(found, |f, by| light(f, on(a, by)));
    count(after) + count(before)
}

/// The squares of two by two in one colour between two rows.
fn squares(a: Line, b: Line, inner: Line) -> usize {
    let both = join(same(a, inner), same(b, inner), |a, b| a & b);
    let equal = join(a, b, |a, b| !(a ^ b));
    count(join(both, equal, |both, equal| both & equal))
}

/// Ten points for each five percent away from half dark.
fn balance(dark: usize, all: usize) -> usize {
    let away = (dark * 20).abs_diff(all * 10);
    away.div_ceil(all).saturating_sub(1) * 10
}

/// The mask that disturbs a scanner least; of equal ones the first.
fn least(grid: &Grid, level: EcLevel) -> u32 {
    let dark = Lines::new(&grid.dark, grid.width);
    let free: Vec<bool> = grid.fixed.iter().map(|fixed| !fixed).collect();
    let free = Lines::new(&free, grid.width);
    let points = |mask: &u32| {
        let mut lines = dark.masked(&free, *mask);
        for (x, y, dark) in format_modules(level_bits(level) << 3 | mask, grid.width) {
            lines.set(x, y, dark);
        }
        lines.penalty()
    };
    (0..8).min_by_key(points).unwrap_or(0)
}

/// The modules with the wanted mask on, or with the best one.
pub(super) fn best(grid: &Grid, level: EcLevel, wanted: Option<u8>) -> Vec<bool> {
    let mask = wanted.map_or_else(|| least(grid, level), u32::from);
    masked(grid, level, mask)
}

#[cfg(test)]
mod tests {
    use super::super::place;
    use super::*;

    /// The points counted one module after the other, as the standard tells it.
    fn penalty(dark: &[bool], width: usize) -> usize {
        let rows: usize = dark.chunks(width).map(|r| line(r.iter().copied())).sum();
        let columns: usize = (0..width)
            .map(|x| line(dark[x..].iter().copied().step_by(width)))
            .sum();
        rows + columns + blocks(dark, width) + uneven(dark)
    }

    /// Points of one row or column: runs of five and more of one colour, and
    /// what looks like a finder pattern with light beside it. Outside the code
    /// it is light.
    fn line(modules: impl Iterator<Item = bool>) -> usize {
        const FINDER: [u32; 2] = [0b101_1101_0000, 0b000_0101_1101];
        let (mut points, mut run, mut last, mut seen) = (0, 0, None, 0u32);
        let mut look = |dark: bool| {
            seen = (seen << 1 | u32::from(dark)) & 0x7FF;
            usize::from(FINDER.contains(&seen)) * 40
        };
        for dark in modules {
            run = if last == Some(dark) { run + 1 } else { 1 };
            last = Some(dark);
            points += match run {
                5 => 3,
                6.. => 1,
                _ => 0,
            };
            points += look(dark);
        }
        points + (0..4).map(|_| look(false)).sum::<usize>()
    }

    /// Three points for each square of two by two in one colour.
    fn blocks(dark: &[bool], width: usize) -> usize {
        let squares = dark.chunks(width).zip(dark.chunks(width).skip(1));
        let count = |(a, b): (&[bool], &[bool])| {
            a.windows(2)
                .zip(b.windows(2))
                .filter(|(a, b)| a[0] == a[1] && a[1] == b[0] && b[0] == b[1])
                .count()
        };
        squares.map(count).sum::<usize>() * 3
    }

    /// Ten points for each five percent away from half dark.
    fn uneven(dark: &[bool]) -> usize {
        let count = dark.iter().filter(|d| **d).count();
        let away = (count * 20).abs_diff(dark.len() * 10);
        away.div_ceil(dark.len()).saturating_sub(1) * 10
    }

    fn of(text: &str) -> usize {
        line(text.chars().map(|c| c == '#'))
    }

    /// The table is made while compiling; here the same is made again.
    #[test]
    fn the_table_of_turns_is_what_each_mask_turns() {
        for (mask, table) in (0..).zip(&TURNS) {
            let empty = [[LIGHT; 12]; 2];
            assert_eq!(
                (0..12).fold(empty, |all, line| with_line(all, mask, line)),
                *table
            );
        }
    }

    /// The proofs in Lean are about these masks, one number for each row.
    #[test]
    fn the_proofs_speak_of_these_masks() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/proofs/QrcProofs/Masks.lean");
        let lean = std::fs::read_to_string(path).unwrap();
        let (_, list) = lean.split_once("def firstTurns : List Nat := [").unwrap();
        let (list, _) = list.split_once(']').unwrap();
        let ours = (0..96).map(|i| {
            (0..12)
                .map(|x| u32::from(turns(i / 12, x, i as usize % 12)) << x)
                .sum()
        });
        let ours: Vec<u32> = ours.collect();
        let number = |n: &str| u32::from_str_radix(n.trim().trim_start_matches("0x"), 16);
        assert_eq!(
            list.split(',')
                .map(|n| number(n).unwrap())
                .collect::<Vec<_>>(),
            ours
        );
    }

    #[test]
    fn runs_cost_from_five_on() {
        assert_eq!(of("####.####.####"), 0);
        assert_eq!(of("#####.#"), 3);
        assert_eq!(of("########"), 6);
    }

    #[test]
    fn a_finder_costs_on_each_light_side() {
        assert_eq!(of("#.###.#"), 80, "outside is light");
        assert_eq!(of("##.#.###.#.##"), 0);
        assert_eq!(of("##.#.###.#....#"), 40);
    }

    #[test]
    fn squares_and_an_uneven_balance_cost() {
        assert_eq!(blocks(&[true; 9], 3), 12);
        assert_eq!(blocks(&[true, false, false, true], 2), 0);
        assert_eq!(uneven(&[true, false]), 0);
        assert_eq!(uneven(&[true; 100]), 90);
    }

    /// Any data, without a pattern that a mask could be good at.
    fn noise(length: usize) -> Vec<u8> {
        let next = |seed: &mut u32| {
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            Some((*seed >> 24) as u8)
        };
        core::iter::from_fn({
            let mut seed = 7;
            move || next(&mut seed)
        })
        .take(length)
        .collect()
    }

    #[test]
    fn whole_lines_count_the_points_that_single_modules_do() {
        for version in 1..=40 {
            let words = place::words(version);
            for data in [noise(words), vec![0; words], vec![0xFF; words]] {
                let grid = Grid::new(version, &data);
                let points = |mask: u32| penalty(&masked(&grid, EcLevel::Q, mask), grid.width);
                for mask in 0..8 {
                    let dark = masked(&grid, EcLevel::Q, mask);
                    let lines = Lines::new(&dark, grid.width);
                    assert_eq!(lines.penalty(), points(mask), "{version} {mask}");
                }
                let first = (0..8).min_by_key(|mask| points(*mask));
                assert_eq!(Some(least(&grid, EcLevel::Q)), first, "{version}");
            }
        }
    }
}
