// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The figure that a design has as a whole.

/// The figure around the code. The code stands in it whole, with its quiet
/// zone; around it the figure is filled with modules that mean nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outline {
    /// The code alone.
    #[default]
    None,
    /// A round disc.
    Circle,
    /// A heart.
    Heart,
    /// A six-sided comb.
    Hexagon,
    /// A coat of arms.
    Shield,
    /// A speech bubble.
    Bubble,
    /// The letter b of Beonux, with the code in its bowl. The name and the
    /// mark belong to Beonux: use it for Beonux only.
    Beonux,
}

/// Where the code stands in a figure one unit wide.
pub(super) struct Place {
    /// The height of the figure.
    pub height: f64,
    /// The side of the square for the code with its quiet zone.
    pub side: f64,
    /// The height at which the middle of that square lies.
    pub middle: f64,
}

/// Whether a point lies in a rectangle at (`left`, `top`) with round corners.
fn in_round(
    (x, y): (f64, f64),
    (left, top): (f64, f64),
    (width, height): (f64, f64),
    r: f64,
) -> bool {
    let away = |p: f64, from: f64, size: f64| (from + r - p).max(p - (from + size - r)).max(0.0);
    let inside = |p: f64, from: f64, size: f64| (from..=from + size).contains(&p);
    inside(x, left, width)
        && inside(y, top, height)
        && away(x, left, width).hypot(away(y, top, height)) <= r
}

/// The width of the letter b in the units of its drawing.
const LETTER: f64 = 15.5;

impl Outline {
    /// Every figure with its name.
    pub const ALL: [(&'static str, Outline); 7] = [
        ("none", Outline::None),
        ("circle", Outline::Circle),
        ("heart", Outline::Heart),
        ("hexagon", Outline::Hexagon),
        ("shield", Outline::Shield),
        ("bubble", Outline::Bubble),
        ("beonux", Outline::Beonux),
    ];

    pub(super) fn place(self) -> Place {
        let (height, side, middle) = match self {
            Outline::None => (1.0, 1.0, 0.5),
            Outline::Circle => (1.0, 0.68, 0.5),
            Outline::Heart => (0.98, 0.6, 0.42),
            Outline::Hexagon => (1.155, 0.7, 0.5775),
            Outline::Shield => (1.15, 0.74, 0.4),
            Outline::Bubble => (1.12, 0.84, 0.47),
            Outline::Beonux => (21.5 / LETTER, 10.5 / LETTER, 13.75 / LETTER),
        };
        Place {
            height,
            side,
            middle,
        }
    }

    /// Whether the point belongs to the figure.
    pub(super) fn covers(self, x: f64, y: f64) -> bool {
        let off = (x - 0.5).abs();
        match self {
            // Without a figure nobody asks: the code takes all the room.
            Outline::None | Outline::Circle => off.hypot(y - 0.5) <= 0.5,
            Outline::Heart => {
                let (a, b) = (off * 2.3, 1.25 - y * 2.3);
                (a * a + b * b - 1.0).powi(3) <= a * a * b.powi(3)
            }
            Outline::Hexagon => (y - 0.5775).abs() <= 0.5775 - off * 0.5775,
            Outline::Shield => {
                let down = ((y - 0.45) / 0.7).max(0.0);
                off <= 0.5 * (1.0 - down * down)
            }
            Outline::Bubble => {
                let tail = y >= 0.8 && x >= 0.2 && x - 0.2 <= (1.12 - y) * 0.8;
                tail || in_round((x, y), (0.0, 0.0), (1.0, 0.94), 0.14)
            }
            Outline::Beonux => {
                let at = (x * LETTER, y * LETTER);
                let bowl = in_round(at, (0.0, 6.0), (LETTER, LETTER), 5.0);
                bowl || in_round(at, (0.0, 0.0), (2.5, 16.0), 1.25)
            }
        }
    }
}
