// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Masks: eight patterns laid over the data, of which the one with the
//! fewest places that disturb a scanner is kept (ISO/IEC 18004, 7.8).

use super::place::Grid;
use super::EcLevel;

/// Whether mask `mask` turns the module in column `x`, row `y`.
pub(super) fn turns(mask: u32, x: usize, y: usize) -> bool {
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
    let modules = grid.dark.iter_mut().zip(&grid.fixed).enumerate();
    for (i, (dark, _)) in modules.filter(|(_, (_, fixed))| !**fixed) {
        *dark ^= turns(mask, i % grid.width, i / grid.width);
    }
    grid.dark
}

/// The modules with the best mask on.
pub(super) fn best(grid: &Grid, level: EcLevel) -> Vec<bool> {
    let first = masked(grid, level, 0);
    let mut least = penalty(&first, grid.width);
    let mut kept = first;
    for mask in 1..8 {
        let dark = masked(grid, level, mask);
        let points = penalty(&dark, grid.width);
        if points < least {
            (least, kept) = (points, dark);
        }
    }
    kept
}

fn penalty(dark: &[bool], width: usize) -> usize {
    let rows: usize = dark.chunks(width).map(|r| line(r.iter().copied())).sum();
    let columns: usize = (0..width)
        .map(|x| line(dark[x..].iter().copied().step_by(width)))
        .sum();
    rows + columns + blocks(dark, width) + balance(dark)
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
fn balance(dark: &[bool]) -> usize {
    let count = dark.iter().filter(|d| **d).count();
    let away = (count * 20).abs_diff(dark.len() * 10);
    away.div_ceil(dark.len()).saturating_sub(1) * 10
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> usize {
        line(text.chars().map(|c| c == '#'))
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
        assert_eq!(balance(&[true, false]), 0);
        assert_eq!(balance(&[true; 100]), 90);
    }
}
