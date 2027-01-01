// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From bytes to the shortest row of bits, padded to whole codewords.

use super::kanji::{self, Place};
use super::mode::{Mode, MODES};
use super::{ecc, EcLevel, QrError};

/// "What follows is UTF-8": the ECI mode and its number, 26.
const UTF8: (u32, u32) = (0b0111, 26);
const UTF8_BITS: usize = 12;

/// The versions whose character counts have the same length.
const RANGES: [(u8, u8); 3] = [(1, 9), (10, 26), (27, 40)];

/// The data, and what is known about it.
pub(super) struct Text<'a> {
    data: &'a [u8],
    places: Vec<Place>,
    /// For one of several codes that belong together: the bits at its front.
    front: Option<u32>,
}

/// Bits of [`Text::front`].
const FRONT: usize = 20;

impl<'a> Text<'a> {
    pub(super) fn new(data: &'a [u8]) -> Self {
        Text {
            data,
            places: vec![Place::Out; data.len()],
            front: None,
        }
    }

    /// Japanese letters may be written in the mode made for them.
    pub(super) fn with_kanji(mut self) -> Self {
        self.places = kanji::places(self.data);
        self
    }

    /// What a stretch in each mode costs that begins at the byte `at`, in
    /// sixths of a bit. One of Japanese letters begins with a whole letter.
    fn heads(&self, at: usize, size: usize) -> Costs {
        let starts = self.places.get(at) == Some(&Place::First);
        MODES.map(|mode| {
            let head = mode.head(size).filter(|_| mode != Mode::Kanji || starts);
            head.map(|bits| bits * 6)
        })
    }

    /// The code is number `at` of `count`, both from 0 and 1, whose bytes add
    /// up to `parity`.
    pub(super) fn part(mut self, at: usize, count: usize, parity: u8) -> Self {
        let number = (at << 4 | (count - 1)) as u32;
        self.front = Some(0b0011 << 16 | number << 8 | u32::from(parity));
        self
    }
}

/// A stretch of the data in one mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Segment {
    mode: Mode,
    length: usize,
}

/// A row of bits, the first bit highest.
#[derive(Default)]
pub(super) struct Bits {
    pub(super) bytes: Vec<u8>,
    pub(super) length: usize,
}

impl Bits {
    pub(super) fn push(&mut self, value: u32, count: usize) {
        for i in (0..count).rev() {
            if self.length % 8 == 0 {
                self.bytes.push(0);
            }
            if let (Some(last), 1) = (self.bytes.last_mut(), value >> i & 1) {
                *last |= 0x80 >> (self.length % 8);
            }
            self.length += 1;
        }
    }
}

/// What the data so far takes at least when it ends in each of the modes.
type Costs = [Option<usize>; 4];

/// The modes that write the text in the fewest bits, one per byte; `None`
/// when this size has no mode for it.
///
/// `cost[m]` is what the data so far takes when the next byte is written in
/// mode `m`, in sixths of a bit; `from[i][m]` is the mode of byte `i` on the
/// cheapest way there.
fn modes(text: &Text<'_>, size: usize) -> Option<Vec<Mode>> {
    let mut cost = text.heads(0, size);
    let mut from = Vec::with_capacity(text.data.len());
    for (i, (&byte, &place)) in text.data.iter().zip(&text.places).enumerate() {
        let next = MODES.map(|mode| {
            let before = cost[mode as usize].filter(|_| mode.takes(byte, place));
            before.map(|c| c + mode.sixths())
        });
        // A letter of three bytes is written whole.
        let ends = [true, true, true, place == Place::Last];
        let (moved, origin) = switch(next, text.heads(i + 1, size), ends);
        cost = moved;
        from.push(origin);
    }
    cheapest(cost).map(|end| walk_back(&from, end))
}

/// Lets every mode begin after the cheapest other one that may end here, if
/// that is cheaper than going on. Bits are whole at the end of a stretch.
fn switch(kept: Costs, heads: Costs, ends: [bool; 4]) -> (Costs, [usize; 4]) {
    let mut cost = kept;
    let mut origin = [0, 1, 2, 3];
    for from in (0..4).filter(|m| ends[*m]) {
        let Some(spent) = kept[from] else { continue };
        for to in 0..4 {
            let Some(head) = heads[to] else { continue };
            let new = spent.div_ceil(6) * 6 + head;
            if cost[to].is_none_or(|c| new < c) {
                cost[to] = Some(new);
                origin[to] = from;
            }
        }
    }
    (cost, origin)
}

fn cheapest(cost: Costs) -> Option<usize> {
    let ends = (0..4).filter_map(|m| cost[m].map(|cost| (cost, m)));
    ends.min().map(|(_, m)| m)
}

fn walk_back(from: &[[usize; 4]], end: usize) -> Vec<Mode> {
    let mut mode = end;
    let mut modes: Vec<Mode> = from
        .iter()
        .rev()
        .map(|origin| {
            mode = origin[mode];
            MODES[mode]
        })
        .collect();
    modes.reverse();
    modes
}

/// The stretches that take the fewest bits, or `None` when this size has no
/// mode for the text.
pub(super) fn segments(text: &Text<'_>, size: usize) -> Option<Vec<Segment>> {
    let mut found: Vec<Segment> = Vec::new();
    for mode in modes(text, size)? {
        match found.last_mut() {
            Some(last) if last.mode == mode => last.length += 1,
            _ => found.push(Segment { mode, length: 1 }),
        }
    }
    Some(found)
}

/// Whether a scanner needs to be told that this is UTF-8: some bytes are
/// neither ASCII nor in a mode of their own.
pub(super) fn needs_mark(text: &Text<'_>, segments: &[Segment]) -> bool {
    if text.data.is_ascii() || core::str::from_utf8(text.data).is_err() {
        return false;
    }
    let mut rest = text.data;
    segments.iter().any(|segment| {
        let (now, later) = rest.split_at(segment.length);
        rest = later;
        segment.mode == Mode::Byte && !now.is_ascii()
    })
}

/// Bits of all stretches, each with its mode and its count.
pub(super) fn length(segments: &[Segment], size: usize) -> usize {
    let one = |s: &Segment| s.mode.head(size).unwrap_or(0) + s.mode.bits(s.length);
    segments.iter().map(one).sum()
}

/// A text as the versions of one range write it.
struct Plan {
    segments: Vec<Segment>,
    mark: bool,
    need: usize,
}

impl Plan {
    fn new(text: &Text<'_>, range: usize) -> Self {
        let segments = segments(text, range).unwrap_or_default();
        let mark = needs_mark(text, &segments);
        let front = text.front.map_or(0, |_| FRONT);
        let need = length(&segments, range) + if mark { UTF8_BITS } else { 0 } + front;
        Plan {
            segments,
            mark,
            need,
        }
    }

    fn write(&self, text: &Text<'_>, range: usize) -> Bits {
        let mut bits = Bits::default();
        if let Some(front) = text.front {
            bits.push(front, FRONT);
        }
        if self.mark {
            bits.push(UTF8.0, 4);
            bits.push(UTF8.1, 8);
        }
        write(&mut bits, text, &self.segments, range);
        bits
    }
}

/// The smallest version for the text, `least` or more, and its codewords
/// before the error correction.
pub(super) fn encode(text: &Text<'_>, level: EcLevel, least: u8) -> Result<(u8, Vec<u8>), QrError> {
    // The largest code holds 7089 digits: do not weigh modes for more.
    if text.data.len() > 7089 {
        return Err(QrError::DataTooLong);
    }
    let ranges = RANGES.into_iter().enumerate();
    for (range, (first, last)) in ranges.filter(|(_, (_, last))| *last >= least) {
        let plan = Plan::new(text, range);
        let fits = |v: &u8| plan.need <= ecc::data_words(*v, level) * 8;
        if let Some(version) = (first.max(least)..=last).find(fits) {
            let bits = plan.write(text, range);
            return Ok((version, pad(bits, ecc::data_words(version, level))));
        }
    }
    Err(QrError::DataTooLong)
}

/// The codewords of the text in a given version, and how many of them a
/// scanner reads before it stops.
pub(super) fn encode_in(
    text: &Text<'_>,
    version: u8,
    level: EcLevel,
) -> Result<(Vec<u8>, usize), QrError> {
    let (least, _) = encode(text, level, version)?;
    if least > version {
        return Err(QrError::DataTooLong);
    }
    let range = RANGES.iter().filter(|(_, last)| *last < version).count();
    let bits = Plan::new(text, range).write(text, range);
    let words = ecc::data_words(version, level);
    let used = (bits.length + 4).div_ceil(8).min(words);
    Ok((pad(bits, words), used))
}

/// Adds the stretches, each with its mode and its count.
#[allow(clippy::cast_possible_truncation)] // at most 7089 characters
pub(super) fn write(bits: &mut Bits, text: &Text<'_>, segments: &[Segment], size: usize) {
    let mut rest = text.data;
    for segment in segments {
        let (now, later) = rest.split_at(segment.length);
        rest = later;
        let (indicator, length) = segment.mode.indicator(size);
        bits.push(indicator, length);
        let count = segment.mode.characters(now.len()) as u32;
        bits.push(count, segment.mode.count_bits(size).unwrap_or(0));
        let (group, lengths) = segment.mode.group();
        for part in now.chunks(group) {
            bits.push(segment.mode.value(part), lengths[part.len()]);
        }
    }
}

/// Ends the row with up to four zeros, fills the byte, and fills the rest
/// with the two bytes the standard names.
fn pad(mut bits: Bits, words: usize) -> Vec<u8> {
    let end = (words * 8 - bits.length).min(4);
    bits.push(0, end);
    let mut bytes = bits.bytes;
    let filled = bytes.len();
    bytes.extend([0xEC, 0x11].iter().cycle().take(words - filled));
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every stretch that may begin at the byte `at`.
    fn stretches(text: &Text<'_>, at: usize) -> Vec<(Mode, usize)> {
        let whole = |mode: Mode, length: usize| {
            mode != Mode::Kanji || (text.places[at] == Place::First && length % 3 == 0)
        };
        let all = MODES.into_iter().flat_map(|mode| {
            let bytes = text.data[at..].iter().zip(&text.places[at..]);
            let run = bytes.take_while(|(b, p)| mode.takes(**b, **p)).count();
            (1..=run).map(move |length| (mode, length))
        });
        all.filter(|(mode, length)| whole(*mode, *length)).collect()
    }

    /// The best split by trying every one: slow, and certain.
    fn shortest(text: &Text<'_>, range: usize) -> usize {
        let mut best = vec![0; text.data.len() + 1];
        for at in (0..text.data.len()).rev() {
            let bits = stretches(text, at).into_iter().map(|(mode, length)| {
                mode.head(range).unwrap() + mode.bits(length) + best[at + length]
            });
            best[at] = bits.min().unwrap();
        }
        best[0]
    }

    /// Text in runs of the letters of `alphabet`: single changes never pay
    /// off.
    fn runs(alphabet: &[char], length: usize, seed: &mut u32) -> String {
        let mut letter = || {
            *seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            alphabet[(*seed >> 16) as usize % alphabet.len()]
        };
        let runs = (0..length.div_ceil(5)).map(|_| letter().to_string().repeat(5));
        runs.collect::<String>().chars().take(length).collect()
    }

    #[test]
    fn no_other_split_is_shorter() {
        let mut seed = 1;
        for length in 0..60 {
            for range in 0..3 {
                for alphabet in [
                    &['0', '1', '9', 'A', 'Z', '%', 'a', 'é'][..],
                    &['7', 'x', '点', '茗'],
                ] {
                    let text = runs(alphabet, length, &mut seed);
                    for text in [
                        Text::new(text.as_bytes()),
                        Text::new(text.as_bytes()).with_kanji(),
                    ] {
                        let found = segments(&text, range).unwrap();
                        assert_eq!(super::length(&found, range), shortest(&text, range));
                    }
                }
            }
        }
    }

    #[test]
    fn the_words_are_those_of_the_example() {
        // ISO/IEC 18004, annex I: 01234567 in version 1-M.
        let (version, words) = encode(&Text::new(b"01234567"), EcLevel::M, 1).unwrap();
        assert_eq!(version, 1);
        assert_eq!(
            words,
            [
                0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11,
                0xEC, 0x11
            ]
        );
    }

    #[test]
    fn only_text_beyond_ascii_is_marked() {
        let marked = |text: Text<'_>| Plan::new(&text, 0).mark;
        assert!(!marked(Text::new(b"plain")));
        assert!(marked(Text::new("Genève".as_bytes())));
        assert!(!marked(Text::new(&[0xFF, 0xFE])), "not UTF-8 at all");
        assert!(marked(Text::new("点".as_bytes())));
        assert!(!marked(Text::new("点".as_bytes()).with_kanji()));
    }

    #[test]
    fn the_largest_data_fits_and_one_more_does_not() {
        for (level, digits, letters, bytes) in [
            (EcLevel::L, 7089, 4296, 2953),
            (EcLevel::M, 5596, 3391, 2331),
            (EcLevel::Q, 3993, 2420, 1663),
            (EcLevel::H, 3057, 1852, 1273),
        ] {
            for (byte, most) in [(b'7', digits), (b'A', letters), (b'a', bytes)] {
                assert_eq!(
                    encode(&Text::new(&vec![byte; most]), level, 1).unwrap().0,
                    40
                );
                let more = encode(&Text::new(&vec![byte; most + 1]), level, 1);
                assert_eq!(more.unwrap_err(), QrError::DataTooLong);
            }
        }
    }
}
