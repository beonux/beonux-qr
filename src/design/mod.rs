// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Codes with colours, a figure around them and a line of text below.
//!
//! What a scanner needs stays, whatever the design: dark on light with a
//! contrast of 4.5 to 1, and nothing on top of the code. A figure is the code:
//! solid ink, with the light modules flowing through it.
//!
//! ```
//! use qrc::design::{Design, Outline, Palette};
//! use qrc::QRCode;
//!
//! let design = Design {
//!     palette: Palette::named("beonux-porcelain").unwrap(),
//!     outline: Outline::Heart,
//!     caption: "Scan to play".to_string(),
//!     ..Design::default()
//! };
//! let code = QRCode::from_string("https://example.com/play".to_string());
//! let picture = code.designed(&design)?;
//! assert!(picture.to_svg(600).starts_with("<svg"));
//! # Ok::<(), qrc::design::DesignError>(())
//! ```

mod brush;
mod error;
mod figure;
mod letter;
mod letters;
mod logo;
mod outline;
mod paint;
mod palette;
mod print;

pub use error::DesignError;
pub use logo::Logo;
pub use outline::Outline;
pub use paint::Artwork;
pub use palette::{Palette, Rgb};

use crate::render::{full_width, CORNER, QUIET};
use crate::{Color, ModuleShape, QRCode, QrCode};
use paint::{Form, Part};

/// The form of the three eyes, by which a scanner finds the code, when it has
/// no figure. In a figure the eyes are always round.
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
    /// The figure that the code is.
    pub outline: Outline,
    /// The form of the three eyes.
    pub eyes: Eyes,
    /// The modules. `None` takes the shape of the code, and in a figure lines
    /// that flow into each other instead of squares.
    pub modules: Option<ModuleShape>,
    /// A line below, such as `Scan to play`: up to 24 letters, digits, spaces
    /// and `. , ! ? % & - ' / : +`. Empty for none.
    pub caption: String,
    /// A picture in the middle, about a fifth as wide as the code, which gets
    /// stronger or larger until it can do without what lies under it. Not in a
    /// figure.
    pub logo: Option<Logo>,
    /// The paper is not painted, and what lies behind shows through. It has to
    /// be as light as the paper of the palette: nothing can check that here. A
    /// figure still paints the light modules in it.
    pub transparent: bool,
    /// What a screen reader says: never the text of the code. Empty for the
    /// caption, or for `QR code` without one.
    pub title: String,
}

impl Design {
    /// The modules of a figure, for a code with this shape.
    fn pattern(&self, shape: ModuleShape) -> ModuleShape {
        let flowing = if shape == ModuleShape::Square {
            ModuleShape::RoundedSquare
        } else {
            shape
        };
        self.modules.unwrap_or(flowing)
    }
}

impl Design {
    /// What a screen reader says.
    fn title(&self) -> String {
        let words = [&self.title, &self.caption].into_iter();
        let mut words = words.filter(|words| !words.trim().is_empty());
        words.next().map_or("QR code".to_string(), String::clone)
    }
}

/// The most characters of a caption: more would be too small to read.
const LONGEST: usize = 24;

/// Paper around a code without a figure, in modules, beyond its quiet zone.
const MARGIN: usize = 2;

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

/// An eye at a place: a dark ring, and a dark square in it. Nothing is
/// painted between them, so that a clear ground stays clear.
fn eye(design: &Design, (left, top): (f64, f64)) -> Vec<Part> {
    let part = |(x, y): (f64, f64), (width, height): (f64, f64), form: Form| Part {
        left: left + x,
        top: top + y,
        width,
        height,
        form,
        colour: design.palette.eyes,
    };
    let square = |radius| Form::Corners([radius; 4]);
    let mut all = vec![
        part((0.0, 0.0), (7.0, 1.0), square(0.0)),
        part((6.0, 0.0), (1.0, 7.0), square(0.0)),
        part((0.0, 6.0), (7.0, 1.0), square(0.0)),
        part((0.0, 0.0), (1.0, 7.0), square(0.0)),
        part((2.0, 2.0), (3.0, 3.0), square(design.eyes.corner(3.0))),
    ];
    let bend = design.eyes.corner(5.0);
    if bend > 0.0 {
        let far = 6.0 - bend;
        let corners = [(1.0, 1.0), (far, 1.0), (far, far), (1.0, far)];
        let forms = [0, 1, 2, 3].map(Form::Fillet);
        let bends = corners.into_iter().zip(forms);
        all.extend(bends.map(|(at, form)| part(at, (bend, bend), form)));
    }
    all
}

/// The eyes of a code.
#[allow(clippy::cast_precision_loss)] // below a thousand
fn eyes(design: &Design, code: &QrCode, (left, top): (usize, usize)) -> Vec<Part> {
    let at = |(x, y)| ((left + x) as f64, (top + y) as f64);
    code.eyes()
        .flat_map(|place| eye(design, at(place)))
        .collect()
}

/// The caption in the middle below a figure, at most as wide as the figure.
#[allow(clippy::cast_precision_loss)] // below a thousand
fn caption(
    design: &Design,
    width: usize,
    margin: f64,
    top: f64,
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
                left: margin + left + (i * letters::STEP + x) as f64 * size,
                top: top + 1.0 + y as f64 * size,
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
    /// Draws the code in a [`Design`].
    ///
    /// # Errors
    ///
    /// Returns a [`DesignError`] when the data does not fit a code, when the
    /// colours are too close for a scanner, when a figure or a Micro QR code is
    /// to carry a logo or a Micro QR code is to be a figure, or when the
    /// caption is too long or has a character that cannot be drawn.
    #[allow(clippy::cast_precision_loss)] // below a thousand
    pub fn designed(&self, design: &Design) -> Result<Artwork, DesignError> {
        if !design.palette.can_be_scanned() {
            return Err(DesignError::Contrast);
        }
        let figure = design.outline != Outline::None;
        if self.wishes.micro && (figure || design.logo.is_some()) {
            return Err(DesignError::Micro);
        }
        if figure && design.logo.is_some() {
            return Err(DesignError::LogoInFigure);
        }
        match design.outline {
            Outline::None => self.alone(design),
            Outline::Beonux => letter::draw(self, design),
            _ => figure::draw(self, design),
        }
    }

    /// The code alone, with its quiet zone.
    #[allow(clippy::cast_precision_loss)] // below a thousand
    fn alone(&self, design: &Design) -> Result<Artwork, DesignError> {
        let corner = (MARGIN + QUIET, MARGIN + QUIET);
        let (code, logo) = logo::choose(self, design, corner)?;
        let side = full_width(&code);
        let below = (2 * MARGIN + side) as f64;
        let (words, room) = caption(design, side, MARGIN as f64, below - 1.0)?;

        let shape = design.modules.unwrap_or(self.shape);
        let hidden = |(x, y): (usize, usize)| {
            let at = (x - corner.0, y - corner.1);
            logo.as_ref().is_some_and(|(_, field)| field.holds(at))
        };
        let modules = dark_modules(&code, corner).into_iter();
        let mut parts: Vec<Part> = modules
            .filter(|at| !hidden(*at))
            .map(|at| module(shape, at, design.palette.ink))
            .collect();
        parts.extend(eyes(design, &code, corner));
        parts.extend(words);
        Ok(Artwork {
            width: (side + 2 * MARGIN) as f64,
            height: below + room,
            paper: design.palette.paper,
            clear: design.transparent,
            title: design.title(),
            logo: logo.map(|(placed, _)| placed),
            parts,
        })
    }
}

/// The dark modules of a code at a place, without its eyes.
fn dark_modules(code: &QrCode, (left, top): (usize, usize)) -> Vec<(usize, usize)> {
    let width = code.width();
    let shown = |&(x, y): &(usize, usize)| code[(x, y)] == Color::Dark && !code.in_eye(x, y);
    let all = (0..width * width).map(|i| (i % width, i / width));
    let moved = |(x, y)| (left + x, top + y);
    all.filter(shown).map(moved).collect()
}
