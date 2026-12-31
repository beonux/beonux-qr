// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Codes with colours, a figure around them and a line of text below.
//!
//! What a scanner needs stays, whatever the design: dark on light with a
//! contrast of 4.5 to 1, and nothing on top of the code. A figure is filled
//! around the code and its four light modules. The b of Beonux is the code.
//!
//! ```
//! use qrc::design::{Design, Outline, Palette};
//! use qrc::{ModuleShape, QRCode};
//!
//! let design = Design {
//!     palette: Palette::named("beonux-porcelain").unwrap(),
//!     outline: Outline::Heart,
//!     caption: "Scan to play".to_string(),
//!     ..Design::default()
//! };
//! let code = QRCode::from_string("https://example.com/play".to_string())
//!     .with_shape(ModuleShape::RoundedSquare);
//! let picture = code.designed(&design)?;
//! assert!(picture.to_svg(600).starts_with("<svg"));
//! # Ok::<(), qrc::design::DesignError>(())
//! ```

mod letter;
mod letters;
mod outline;
mod paint;
mod palette;

pub use outline::Outline;
pub use paint::Artwork;
pub use palette::{Palette, Rgb};

use crate::render::{full_width, in_finder, CORNER, QUIET};
use crate::{Color, ModuleShape, QRCode, QrCode, QrError};
use paint::{Form, Part};

/// The form of the three eyes, by which a scanner finds the code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Eyes {
    /// Square, as in the standard: every reader finds them.
    #[default]
    Square,
    /// Round on the inside, like the bowl of the Beonux b. The outer corners
    /// stay sharp: with round ones, strict scanners miss the code.
    Rounded,
}

impl Eyes {
    /// Every form with its name.
    pub const ALL: [(&'static str, Eyes); 2] =
        [("square", Eyes::Square), ("rounded", Eyes::Rounded)];

    /// The radius of the corners of a square that is `side` modules wide. The
    /// outer square keeps its corners: strict scanners measure from them.
    fn corner(self, side: f64) -> f64 {
        if self == Eyes::Square || side > 6.0 {
            return 0.0;
        }
        // More than this, and the curve cuts the middle of a module.
        side * 0.25
    }
}

/// How a code looks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Design {
    /// The colours.
    pub palette: Palette,
    /// The figure around the code.
    pub outline: Outline,
    /// The form of the three eyes.
    pub eyes: Eyes,
    /// A line below, such as `Scan to play`: up to 24 letters, digits, spaces
    /// and `. , ! ? % & - ' / : +`. Empty for none.
    pub caption: String,
}

/// Why there is no picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DesignError {
    /// The data does not fit a code.
    Code(QrError),
    /// The inks are not darker than the paper by 4.5 to 1.
    Contrast,
    /// The text does not fit the letter b, which holds 18 characters or a web
    /// address of up to 27.
    LongText,
    /// The caption has more than 24 characters.
    LongCaption,
    /// The caption has a character that cannot be drawn.
    Letter(char),
}

impl core::fmt::Display for DesignError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DesignError::Code(error) => error.fmt(f),
            DesignError::Contrast => {
                f.write_str("the colours must be darker than the paper, by 4.5 to 1")
            }
            DesignError::LongText => f.write_str(
                "the b holds 18 characters, or a web address of about 25: take a shorter one",
            ),
            DesignError::LongCaption => write!(f, "a caption has up to {LONGEST} characters"),
            DesignError::Letter(letter) => write!(f, "a caption cannot show {letter:?}"),
        }
    }
}

impl std::error::Error for DesignError {}

/// The most characters of a caption: more would be too small to read.
const LONGEST: usize = 24;

/// Paper around the whole figure, in modules.
const MARGIN: usize = 2;

/// Where everything stands, in modules.
struct Plan {
    outline: Outline,
    /// The width of the figure.
    width: usize,
    /// The height of the figure.
    height: usize,
    /// The left edge of the code with its quiet zone, in the figure.
    left: usize,
    /// Its upper edge.
    top: usize,
    /// Its side.
    side: usize,
}

impl Plan {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )] // positive, and below a thousand
    fn new(outline: Outline, side: usize) -> Self {
        let place = outline.place();
        let mut width = (side as f64 / place.side).ceil() as usize;
        // The same on both sides of the code.
        width += (width - side) % 2;
        let unit = width as f64;
        let top = (place.middle * unit - side as f64 / 2.0).round();
        Plan {
            outline,
            width,
            height: (place.height * unit).ceil() as usize,
            left: (width - side) / 2,
            top: top as usize,
            side,
        }
    }

    /// Whether a module belongs to the code or its light border.
    fn of_code(&self, (x, y): (usize, usize)) -> bool {
        let within = |p: usize, from: usize| (from..from + self.side).contains(&p);
        within(x, self.left) && within(y, self.top)
    }

    /// Whether a module belongs to the figure, the code included.
    #[allow(clippy::cast_precision_loss)] // below a thousand
    fn has(&self, (x, y): (usize, usize)) -> bool {
        let at = |p: usize| (p as f64 + 0.5) / self.width as f64;
        x < self.width && self.outline.covers(at(x), at(y))
    }

    /// Whether a module lies on the outer edge of the figure.
    fn on_edge(&self, (x, y): (usize, usize)) -> bool {
        let before = |p: usize| p.wrapping_sub(1);
        let near = [(x + 1, y), (before(x), y), (x, y + 1), (x, before(y))];
        near.into_iter().any(|at| !self.has(at))
    }

    /// The dark modules around the code: every edge, and about half of the rest.
    fn around(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.width * self.height)
            .map(|i| (i % self.width, i / self.width))
            .filter(|&at| self.has(at) && !self.of_code(at))
            .filter(|&at| self.on_edge(at) || speckled(at.0, at.1))
    }
}

/// Whether a module that means nothing is dark: about half are, and the same
/// ones each time.
fn speckled(x: usize, y: usize) -> bool {
    let mixed = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0xC2B2_AE3D);
    (mixed ^ (mixed >> 13)) & 1 == 1
}

/// One module at a column and a row.
#[allow(clippy::cast_precision_loss)] // below a thousand
fn module(shape: ModuleShape, (x, y): (usize, usize), colour: Rgb) -> Part {
    let form = match shape {
        ModuleShape::Square => Form::Corners([0.0; 4]),
        ModuleShape::RoundedSquare => Form::Corners([CORNER; 4]),
        ModuleShape::Circle => Form::Corners([0.5; 4]),
        ModuleShape::Diamond => Form::Diamond,
    };
    Part {
        left: x as f64,
        top: y as f64,
        width: 1.0,
        height: 1.0,
        form,
        colour,
    }
}

/// The three eyes: a dark square, a light one in it, a dark one in that.
#[allow(clippy::cast_precision_loss)] // below a thousand
fn eyes(design: &Design, code: &QrCode, (left, top): (usize, usize)) -> Vec<Part> {
    let (far, palette) = (code.width() - 7, &design.palette);
    let mut parts = Vec::new();
    for (x, y) in [(0, 0), (far, 0), (0, far)] {
        for (inset, colour) in [(0, palette.eyes), (1, palette.paper), (2, palette.eyes)] {
            let side = (7 - 2 * inset) as f64;
            parts.push(Part {
                left: (left + x + inset) as f64,
                top: (top + y + inset) as f64,
                width: side,
                height: side,
                form: Form::Corners([design.eyes.corner(side); 4]),
                colour,
            });
        }
    }
    parts
}

/// The caption in the middle below a figure, at most as wide as the figure.
#[allow(clippy::cast_precision_loss)] // below a thousand
fn caption(
    design: &Design,
    width: usize,
    margin: usize,
    top: usize,
) -> Result<(Vec<Part>, f64), DesignError> {
    let count = design.caption.chars().count();
    match count {
        0 => return Ok((Vec::new(), 0.0)),
        1..=LONGEST => {}
        _ => return Err(DesignError::LongCaption),
    }
    let cells = (count * letters::STEP - 1) as f64;
    let size = (width as f64 / cells).min(1.0);
    let left = (width as f64 - cells * size) / 2.0;
    let mut parts = Vec::new();
    for (i, letter) in design.caption.chars().enumerate() {
        for (x, y) in letters::cells(letter).ok_or(DesignError::Letter(letter))? {
            parts.push(Part {
                left: margin as f64 + left + (i * letters::STEP + x) as f64 * size,
                top: (top + 1) as f64 + y as f64 * size,
                width: size,
                height: size,
                form: Form::Corners([0.0; 4]),
                colour: design.palette.ink,
            });
        }
    }
    Ok((parts, 1.0 + letters::HEIGHT as f64 * size + 1.0))
}

impl QRCode {
    /// Draws the code in a [`Design`], with modules of this code's shape.
    ///
    /// # Errors
    ///
    /// Returns a [`DesignError`] when the data does not fit a code, when the
    /// colours are too close for a scanner, or when the caption is too long or
    /// has a character that cannot be drawn.
    #[allow(clippy::cast_precision_loss)] // below a thousand
    pub fn designed(&self, design: &Design) -> Result<Artwork, DesignError> {
        if !design.palette.can_be_scanned() {
            return Err(DesignError::Contrast);
        }
        if design.outline == Outline::Beonux {
            return letter::draw(self, design);
        }
        self.in_figure(design)
    }

    /// The code in the middle of a figure.
    #[allow(clippy::cast_precision_loss)] // below a thousand
    fn in_figure(&self, design: &Design) -> Result<Artwork, DesignError> {
        let code = self.try_to_qrcode().map_err(DesignError::Code)?;
        let plan = Plan::new(design.outline, full_width(&code));
        let corner = (MARGIN + plan.left + QUIET, MARGIN + plan.top + QUIET);
        let below = 2 * MARGIN + plan.height;
        let (words, room) = caption(design, plan.width, MARGIN, below - 1)?;

        let around = plan.around().map(|(x, y)| (x + MARGIN, y + MARGIN));
        let modules = around.chain(dark_modules(&code, corner));
        let mut parts: Vec<Part> = modules
            .map(|at| module(self.shape, at, design.palette.ink))
            .collect();
        parts.extend(eyes(design, &code, corner));
        parts.extend(words);
        Ok(Artwork {
            width: (plan.width + 2 * MARGIN) as f64,
            height: below as f64 + room,
            paper: design.palette.paper,
            parts,
        })
    }
}

/// The dark modules of a code at a place, without its eyes.
fn dark_modules(code: &QrCode, (left, top): (usize, usize)) -> Vec<(usize, usize)> {
    let width = code.width();
    let shown = |&(x, y): &(usize, usize)| code[(x, y)] == Color::Dark && !in_finder(x, y, width);
    let all = (0..width * width).map(|i| (i % width, i / width));
    let moved = |(x, y)| (left + x, top + y);
    all.filter(shown).map(moved).collect()
}
