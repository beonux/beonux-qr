// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Micro QR codes: one eye, 13 to 17 modules wide, for up to 35 digits
//! (ISO/IEC 18004, versions M2 to M4).
//!
//! M1 is never made: it can only tell that it is damaged, not repair it.

use super::bits::{self, Bits, Text};
use super::mode::MICRO;
use super::{ecc, mask, place::Grid, EcLevel, QrError};

/// One version at one level (ISO/IEC 18004, tables 7 and 9).
struct Kind {
    version: u8,
    level: EcLevel,
    /// Bits for the data.
    room: usize,
    /// Codewords for the error correction.
    checks: usize,
    /// The number of this kind in the format.
    number: u32,
}

const KINDS: [Kind; 7] = [
    kind(2, EcLevel::L, 40, 5, 1),
    kind(2, EcLevel::M, 32, 6, 2),
    kind(3, EcLevel::L, 84, 6, 3),
    kind(3, EcLevel::M, 68, 8, 4),
    kind(4, EcLevel::L, 128, 8, 5),
    kind(4, EcLevel::M, 112, 10, 6),
    kind(4, EcLevel::Q, 80, 14, 7),
];

const fn kind(version: u8, level: EcLevel, room: usize, checks: usize, number: u32) -> Kind {
    Kind {
        version,
        level,
        room,
        checks,
        number,
    }
}

/// The four masks, by their numbers among the eight of the large codes.
const MASKS: [u32; 4] = [1, 4, 6, 7];

impl Kind {
    fn size(&self) -> usize {
        MICRO + usize::from(self.version)
    }

    fn width(&self) -> usize {
        9 + 2 * usize::from(self.version)
    }

    /// The bits of the text, or `None` when they do not fit.
    fn write(&self, text: &Text<'_>) -> Option<Bits> {
        let segments = bits::segments(text, self.size())?;
        if bits::needs_mark(text, &segments) || bits::length(&segments, self.size()) > self.room {
            return None; // There is no way to say "this is UTF-8".
        }
        let mut bits = Bits::default();
        bits::write(&mut bits, text, &segments, self.size());
        Some(self.pad(bits))
    }

    /// Ends the row with zeros, fills the byte, and fills the rest with the
    /// two bytes the standard names. The last half byte of M3 stays empty.
    fn pad(&self, mut bits: Bits) -> Bits {
        let end = 1 + 2 * usize::from(self.version);
        bits.push(0, end.min(self.room - bits.length));
        let whole = bits.length.next_multiple_of(8).min(self.room);
        bits.push(0, whole - bits.length);
        for byte in [0xEC, 0x11].iter().cycle().take((self.room - whole) / 8) {
            bits.push(*byte, 8);
        }
        bits.push(0, self.room - bits.length);
        bits
    }

    /// Data and error correction, bit by bit in the order of the grid.
    fn protected(&self, data: &Bits) -> Vec<bool> {
        let bit = |byte: u8| (0..8).rev().map(move |i| byte >> i & 1 == 1);
        let mut all: Vec<bool> = data.bytes.iter().copied().flat_map(bit).collect();
        all.truncate(self.room);
        let checks = ecc::checks(&data.bytes, self.checks);
        all.extend(checks.into_iter().flat_map(bit));
        all
    }

    fn grid(&self, bits: &[bool]) -> Grid {
        let width = self.width();
        let mut grid = Grid::empty(width);
        for i in 0..width {
            grid.set(i, 0, i % 2 == 0);
            grid.set(0, i, i % 2 == 0);
        }
        grid.finder(0, 0);
        self.format(&mut grid, 0);
        let fixed = grid.fixed.clone();
        let free = path(width).filter(|i| !fixed[*i]);
        for (i, bit) in free.zip(bits) {
            grid.dark[i] = *bit;
        }
        grid
    }

    /// Kind and mask, once, around the eye.
    fn format(&self, grid: &mut Grid, mask: usize) {
        let bits = super::place::checked(self.number << 2 | mask as u32, 10, 0x537) ^ 0x4445;
        for i in 0..8 {
            grid.set(8, i + 1, bits >> i & 1 == 1);
            grid.set(i + 1, 8, bits >> (14 - i) & 1 == 1);
        }
    }

    fn masked(&self, grid: &Grid, mask: usize) -> Vec<bool> {
        let mut grid = grid.clone();
        self.format(&mut grid, mask);
        mask::turn(&mut grid, MASKS[mask]);
        grid.dark
    }
}

/// How well the two edges without an eye can be seen: dark modules in the
/// right column and in the lowest row, the weaker edge counting most.
fn points(dark: &[bool], width: usize) -> usize {
    let right = (1..width).filter(|y| dark[y * width + width - 1]).count();
    let low = (1..width).filter(|x| dark[width * (width - 1) + x]).count();
    right.min(low) * 16 + right.max(low)
}

/// All modules in the order the bits take: columns two wide, from the lower
/// right corner, up and down in turn.
fn path(width: usize) -> impl Iterator<Item = usize> {
    let columns = (2..width).rev().step_by(2).enumerate();
    columns.flat_map(move |(turn, right)| {
        (0..width).flat_map(move |step| {
            let y = if turn % 2 == 0 {
                width - 1 - step
            } else {
                step
            };
            [y * width + right, y * width + right - 1]
        })
    })
}

/// A finished code: version, level, modules.
type Made = (u8, EcLevel, Vec<bool>);

/// The smallest code for the text at this level, `least` or larger.
pub(super) fn encode(
    text: &Text<'_>,
    level: EcLevel,
    least: u8,
    strongest: bool,
    mask: Option<u8>,
) -> Result<Made, QrError> {
    let wide = KINDS
        .iter()
        .filter(|k| k.level >= level && k.version >= least);
    let mut fitting = wide.filter_map(|kind| kind.write(text).map(|bits| (kind, bits)));
    let (mut kind, mut data) = fitting.next().ok_or(QrError::DataTooLong)?;
    for (other, bits) in fitting.filter(|(other, _)| strongest && other.version == kind.version) {
        (kind, data) = (other, bits);
    }
    let grid = kind.grid(&kind.protected(&data));
    let wanted = |m: &usize| mask.is_none_or(|mask| usize::from(mask) == *m);
    let all = (0..MASKS.len())
        .filter(wanted)
        .map(|m| kind.masked(&grid, m));
    let score = |dark: &Vec<bool>| points(dark, grid.width);
    // Of equal ones the first, as with the large codes.
    let best = all.reduce(|a, b| if score(&b) > score(&a) { b } else { a });
    let dark = best.ok_or(QrError::NoSuchMask)?;
    Ok((kind.version, kind.level, dark))
}
