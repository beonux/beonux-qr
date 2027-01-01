// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The figure that a design has as a whole.

/// The figure that the code is. It is solid ink, and the code flows through it
/// as light modules; around the code they go on up to the edge, and mean
/// nothing there. The eyes are round inside, whatever [`Eyes`](super::Eyes)
/// says.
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
    /// The letter b of Beonux. It is the code itself: its strokes are the
    /// modules, and its hole is empty. It holds 21 characters, or 30 in
    /// a web address without a path, whose host it writes in capitals; its error correction is
    /// always [`EcLevel::L`](crate::EcLevel::L). The name and the mark belong
    /// to Beonux: use it for Beonux only.
    Beonux,
}

/// Where the code stands in a figure one unit wide.
pub(super) struct Place {
    /// The height of the figure.
    pub height: f64,
    /// The side of the square for the code.
    pub side: f64,
    /// The height at which the middle of that square lies.
    pub middle: f64,
}

/// A curve from where the last one ended: two points that pull it, and its end.
type Curve = [f64; 6];

/// The right half of each figure, from the middle above to the middle below.
const CIRCLE: [Curve; 2] = [
    [0.776, 0.0, 1.0, 0.224, 1.0, 0.5],
    [1.0, 0.776, 0.776, 1.0, 0.5, 1.0],
];
const HEART: [Curve; 4] = [
    [0.56, 0.045, 0.65, 0.0, 0.755, 0.0],
    [0.9, 0.0, 1.0, 0.115, 1.0, 0.265],
    [1.0, 0.51, 0.79, 0.7, 0.59, 0.885],
    [0.56, 0.913, 0.53, 0.93, 0.5, 0.93],
];
const HEXAGON: [Curve; 7] = [
    [0.535, 0.0, 0.565, 0.01, 0.595, 0.027],
    [0.72, 0.1, 0.81, 0.151, 0.91, 0.21],
    [0.965, 0.242, 1.0, 0.295, 1.0, 0.36],
    [1.0, 0.49, 1.0, 0.61, 1.0, 0.74],
    [1.0, 0.805, 0.965, 0.858, 0.91, 0.89],
    [0.81, 0.949, 0.72, 1.0, 0.595, 1.073],
    [0.565, 1.09, 0.535, 1.1, 0.5, 1.1],
];
const SHIELD: [Curve; 5] = [
    [0.6, 0.0, 0.75, 0.0, 0.83, 0.0],
    [0.935, 0.0, 1.0, 0.065, 1.0, 0.17],
    [1.0, 0.3, 1.0, 0.4, 1.0, 0.5],
    [1.0, 0.8, 0.8, 1.0, 0.59, 1.115],
    [0.56, 1.132, 0.53, 1.14, 0.5, 1.14],
];
const BUBBLE: [Curve; 5] = [
    [0.6, 0.0, 0.62, 0.0, 0.7, 0.0],
    [0.91, 0.0, 1.0, 0.09, 1.0, 0.3],
    [1.0, 0.4, 1.0, 0.55, 1.0, 0.65],
    [1.0, 0.86, 0.91, 0.95, 0.7, 0.95],
    [0.62, 0.95, 0.55, 0.95, 0.5, 0.95],
];
/// What the bubble has at the lower left instead of its first two curves there.
const TAIL: [Curve; 5] = [
    [0.47, 0.95, 0.45, 0.95, 0.43, 0.95],
    [0.38, 1.0, 0.32, 1.08, 0.24, 1.115],
    [0.21, 1.128, 0.195, 1.105, 0.2, 1.08],
    [0.21, 1.03, 0.215, 0.98, 0.21, 0.935],
    [0.07, 0.915, 0.0, 0.83, 0.0, 0.65],
];

/// The left half that mirrors a right half which began at the height `top`.
fn mirrored(right: &[Curve], top: f64) -> Vec<Curve> {
    let starts = std::iter::once([0.5, top]).chain(right.iter().map(|c| [c[4], c[5]]));
    let half = starts
        .zip(right)
        .map(|([x, y], c)| [1.0 - c[2], c[3], 1.0 - c[0], c[1], 1.0 - x, y]);
    let mut left: Vec<Curve> = half.collect();
    left.reverse();
    left
}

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
        // The largest square whose corners, round as the eyes are, lie in the
        // figure with an edge of ink around them.
        let (height, side, middle) = match self {
            // Nobody asks for the first two: they have no edge.
            Outline::None | Outline::Beonux | Outline::Circle => (1.0, 0.675, 0.5),
            Outline::Heart => (0.93, 0.535, 0.42),
            Outline::Hexagon => (1.1, 0.7, 0.55),
            Outline::Shield => (1.14, 0.75, 0.45),
            Outline::Bubble => (1.12, 0.785, 0.475),
        };
        Place {
            height,
            side,
            middle,
        }
    }

    /// The edge of the figure, clockwise from the middle above: the height
    /// where it begins, and its curves.
    pub(super) fn curve(self) -> (f64, Vec<Curve>) {
        let (top, right): (f64, &[Curve]) = match self {
            // Nobody asks for the first two: they have no edge.
            Outline::None | Outline::Beonux | Outline::Circle => (0.0, &CIRCLE),
            Outline::Heart => (0.12, &HEART),
            Outline::Hexagon => (0.0, &HEXAGON),
            Outline::Shield => (0.0, &SHIELD),
            Outline::Bubble => (0.0, &BUBBLE),
        };
        let mut left = mirrored(right, top);
        if self == Outline::Bubble {
            left.splice(..2, TAIL);
        }
        (top, [right.to_vec(), left].concat())
    }
}
