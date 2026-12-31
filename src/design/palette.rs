// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Colours that a scanner can still tell apart.

/// Red, green and blue, as in `#RRGGBB`.
pub type Rgb = [u8; 3];

const WHITE: Rgb = [255; 3];

/// The least contrast between the ink and the paper, as WCAG counts it.
pub(crate) const CONTRAST: f64 = 4.5;

/// The colours of one design. Scanners look for dark on light, so the paper
/// is always the lighter one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The small modules and the caption.
    pub ink: Rgb,
    /// The three eyes in the corners.
    pub eyes: Rgb,
    /// Behind everything.
    pub paper: Rgb,
}

impl Default for Palette {
    fn default() -> Self {
        Palette {
            ink: [0; 3],
            eyes: [0; 3],
            paper: WHITE,
        }
    }
}

/// Palettes that are more than one colour on white: the two themes of Beonux.
const THEMES: [(&str, Palette); 3] = [
    (
        "black",
        Palette {
            ink: [0; 3],
            eyes: [0; 3],
            paper: WHITE,
        },
    ),
    (
        "beonux-dusk",
        Palette {
            ink: [0x0D, 0x0D, 0x18],
            eyes: [0x3E, 0x42, 0x9A],
            paper: [0xF3, 0xF3, 0xFF],
        },
    ),
    (
        "beonux-porcelain",
        Palette {
            ink: [0x2A, 0x23, 0x20],
            eyes: [0x3E, 0x42, 0x9A],
            paper: [0xFB, 0xF8, 0xF3],
        },
    ),
];

/// The accents of Beonux, and the system colours that macOS 27 reports for
/// its light appearance in sRGB.
const ACCENTS: [(&str, Rgb); 21] = [
    ("beonux-blue", [0x3F, 0x86, 0xE8]),
    ("beonux-indigo", [0x6E, 0x73, 0xE0]),
    ("beonux-slate", [0x6A, 0x78, 0x96]),
    ("beonux-rose", [0xC9, 0x5A, 0x86]),
    ("beonux-coral", [0xE0, 0x6A, 0x4E]),
    ("beonux-gilt", [0xC9, 0xA0, 0x4E]),
    ("beonux-green", [0x3F, 0xA8, 0x7A]),
    ("beonux-graphite", [0x8E, 0x8C, 0x96]),
    ("macos-blue", [0x00, 0x88, 0xFF]),
    ("macos-purple", [0xCB, 0x30, 0xE0]),
    ("macos-pink", [0xFF, 0x2D, 0x55]),
    ("macos-red", [0xFF, 0x38, 0x3C]),
    ("macos-orange", [0xFF, 0x8D, 0x28]),
    ("macos-yellow", [0xFF, 0xCC, 0x00]),
    ("macos-green", [0x34, 0xC7, 0x59]),
    ("macos-mint", [0x00, 0xC8, 0xB3]),
    ("macos-teal", [0x00, 0xC3, 0xD0]),
    ("macos-cyan", [0x00, 0xC0, 0xE8]),
    ("macos-indigo", [0x61, 0x55, 0xF5]),
    ("macos-brown", [0xAC, 0x7F, 0x5E]),
    ("macos-gray", [0x8E, 0x8E, 0x93]),
];

impl Palette {
    /// One colour on white. A light colour is made darker, in the same hue,
    /// until a scanner can tell it from the paper.
    ///
    /// ```
    /// use qrc::design::Palette;
    ///
    /// assert_eq!(Palette::of([0, 0, 128]).ink, [0, 0, 128], "dark enough");
    /// assert_eq!(Palette::of([255, 204, 0]).ink, [142, 114, 0], "yellow is not");
    /// ```
    #[must_use]
    pub fn of(colour: Rgb) -> Self {
        let mut ink = colour;
        let mut share = 100;
        while contrast(ink, WHITE) < CONTRAST {
            share -= 1;
            ink = colour.map(|c| (u32::from(c) * share / 100) as u8);
        }
        Palette {
            ink,
            eyes: ink,
            paper: WHITE,
        }
    }

    /// The palette called `name`, one of [`names`](Self::names).
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let theme = THEMES.iter().find(|(n, _)| *n == name).map(|(_, p)| *p);
        let accent = || ACCENTS.iter().find(|(n, _)| *n == name);
        theme.or_else(|| accent().map(|(_, colour)| Self::of(*colour)))
    }

    /// Every name that [`named`](Self::named) knows.
    pub fn names() -> impl Iterator<Item = &'static str> {
        let themes = THEMES.iter().map(|(name, _)| *name);
        themes.chain(ACCENTS.iter().map(|(name, _)| *name))
    }

    /// Whether both inks are darker than the paper by enough.
    pub(crate) fn can_be_scanned(&self) -> bool {
        let darker =
            |ink| luminance(ink) < luminance(self.paper) && contrast(ink, self.paper) >= CONTRAST;
        darker(self.ink) && darker(self.eyes)
    }
}

/// The brightness that an eye sees, 0 to 1 (WCAG 2.2).
fn luminance(colour: Rgb) -> f64 {
    let [r, g, b] = colour.map(|c| {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a) + 0.05, luminance(b) + 0.05);
    (a / b).max(b / a)
}
