// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The same parts as in the SVG, for a printer: PDF and EPS, in millimetres.
//!
//! Both take the same drawing, in the operators of PDF. An EPS explains them
//! to the printer first.

use super::paint::{Artwork, Form, Part};
use super::{DesignError, Rgb};
use miniz_oxide::deflate::compress_to_vec_zlib;
use std::fmt::Write as _;

type Point = (f64, f64);

/// Printer's points in a millimetre.
const POINTS: f64 = 72.0 / 25.4;
/// The widest page that PDF 1.7 allows, in millimetres, rounded down.
const WIDEST: f64 = 5000.0;
/// How far a curve is pulled towards the corner that it goes around, to be a
/// quarter of a circle but for a part in 3600.
const PULL: f64 = 0.552_284_75;

/// The operators of the drawing, for a printer that knows only PostScript.
const WORDS: &str = "/q{gsave}bind def /Q{grestore}bind def \
/cm{6 array astore concat}bind def /rg{setrgbcolor}bind def\n\
/m{moveto}bind def /l{lineto}bind def /c{curveto}bind def \
/h{closepath}bind def /f{fill}bind def\n";

/// A path as it grows, in the operators of PDF.
#[derive(Default)]
struct Path(String);

impl Path {
    fn step(&mut self, points: &[Point], operator: char) {
        for (x, y) in points {
            let _ = write!(self.0, "{} {} ", short(*x), short(*y));
        }
        self.0.push(operator);
        self.0.push('\n');
    }

    fn polygon(&mut self, points: &[Point]) {
        self.step(&points[..1], 'm');
        for point in &points[1..] {
            self.step(&[*point], 'l');
        }
        self.0.push_str("h\n");
    }

    /// A quarter of a circle from one point to another, around a corner.
    fn round(&mut self, from: Point, corner: Point, to: Point) {
        let pull = |end: Point| {
            let along = |a: f64, b: f64| a + (b - a) * PULL;
            (along(end.0, corner.0), along(end.1, corner.1))
        };
        self.step(&[pull(from), pull(to), to], 'c');
    }

    /// A rectangle with these radii, clockwise from the upper left corner.
    fn corners(&mut self, corners: [Point; 4], radii: [f64; 4]) {
        // Where the edge leaves each corner, and where it comes to the next.
        let beside = |i: usize, step| toward(corners[i], corners[(i + step) % 4], radii[i]);
        let (leaves, comes) = (|i| beside(i, 1), |i| beside(i, 3));
        self.step(&[leaves(0)], 'm');
        for i in [1, 2, 3, 0] {
            self.step(&[comes(i)], 'l');
            if radii[i] > 0.0 {
                self.round(comes(i), corners[i], leaves(i));
            }
        }
        self.0.push_str("h\n");
    }

    fn part(&mut self, part: &Part) {
        let (x, y) = (part.left, part.top);
        let (right, low) = (x + part.width, y + part.height);
        let corners = [(x, y), (right, y), (right, low), (x, low)];
        match &part.form {
            Form::Corners(radii) => self.corners(corners, *radii),
            Form::Diamond => {
                let half = part.width / 2.0;
                let (cx, cy) = (x + half, y + half);
                self.polygon(&[(cx, y), (right, cy), (cx, low), (x, cy)]);
            }
            Form::Fillet(solid) => {
                let at = |i: usize| corners[(solid + i) % 4];
                self.step(&[at(0)], 'm');
                self.step(&[at(1)], 'l');
                self.round(at(1), at(0), at(3));
                self.0.push_str("h\n");
            }
            Form::Shape(shape) => {
                self.step(&[shape.start], 'm');
                for curve in &shape.curves {
                    self.step(curve, 'c');
                }
                self.0.push_str("h\n");
            }
        }
    }
}

/// The point `far` along the edge from one corner to the next. Edges lie
/// straight across or straight down.
fn toward(from: Point, next: Point, far: f64) -> Point {
    let along = |a: f64, b: f64| {
        if a == b {
            a
        } else {
            a + far * (b - a).signum()
        }
    };
    (along(from.0, next.0), along(from.1, next.1))
}

/// At most three decimals.
fn short(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// The operator that takes a colour.
fn ink(colour: Rgb) -> String {
    let [r, g, b] = colour.map(|c| short(f64::from(c) / 255.0));
    format!("{r} {g} {b} rg\n")
}

/// Bytes in hexadecimal, in lines that every printer takes.
fn hex(bytes: &[u8]) -> String {
    let line = |bytes: &[u8]| {
        let digits: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        digits + "\n"
    };
    bytes.chunks(40).map(line).collect()
}

/// One thing in a PDF: its dictionary, and its data if it has some.
fn object(dictionary: &str, data: Option<&[u8]>) -> Vec<u8> {
    let Some(data) = data else {
        return format!("<<{dictionary}>>").into_bytes();
    };
    let packed = compress_to_vec_zlib(data, 9);
    let length = packed.len();
    let head = format!("<<{dictionary}/Filter/FlateDecode/Length {length}>>stream\n");
    [head.as_bytes(), &packed, b"\nendstream"].concat()
}

/// A PDF of these things, the first of which is its catalogue and the last
/// the description.
fn file(objects: &[Vec<u8>]) -> Vec<u8> {
    let mut pdf = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut places = String::new();
    for (object, number) in objects.iter().zip(1..) {
        let _ = writeln!(places, "{:010} 00000 n ", pdf.len());
        pdf.extend(format!("{number} 0 obj\n").bytes());
        pdf.extend(object);
        pdf.extend(b"\nendobj\n");
    }
    let (start, last) = (pdf.len(), objects.len());
    let size = last + 1;
    let end = format!(
        "xref\n0 {size}\n0000000000 65535 f \n{places}\
         trailer\n<</Size {size}/Root 1 0 R/Info {last} 0 R>>\nstartxref\n{start}\n%%EOF\n"
    );
    pdf.extend(end.bytes());
    pdf
}

impl Artwork {
    /// The width and height of the page in points, and everything on it.
    fn page(&self, millimetres: f64) -> Result<(f64, f64, String), DesignError> {
        let high = millimetres * self.height / self.width;
        if ![millimetres, high]
            .iter()
            .all(|side| (1.0..=WIDEST).contains(side))
        {
            return Err(DesignError::Width);
        }
        let (width, height) = (short(millimetres * POINTS), short(high * POINTS));
        let scale = millimetres * POINTS / self.width;
        // Parts count from the top, and a page from its foot.
        let page = format!("{scale:.6} 0 0 -{scale:.6} 0 {height} cm\n");
        Ok((width, height, page + &self.drawing()))
    }

    /// The paper, if it is painted, and all parts on it.
    fn drawing(&self) -> String {
        let mut all = String::new();
        if !self.clear {
            let (right, low) = (self.width, self.height);
            let mut path = Path(ink(self.paper));
            path.polygon(&[(0.0, 0.0), (right, 0.0), (right, low), (0.0, low)]);
            all += &(path.0 + "f\n");
        }
        for same in self.parts.chunk_by(|a, b| a.colour == b.colour) {
            let mut path = Path(ink(same[0].colour));
            same.iter().for_each(|part| path.part(part));
            all += &(path.0 + "f\n");
        }
        all
    }

    /// The operator that lays a picture, one wide and high, in its place.
    fn logo_place(&self) -> Option<String> {
        self.logo.as_ref().map(|logo| {
            let low = short(logo.top + logo.height);
            let (wide, high) = (short(logo.width), short(logo.height));
            format!("q {wide} 0 0 -{high} {} {low} cm\n", short(logo.left))
        })
    }

    /// The picture as PDF, so many millimetres wide. Its edges stay sharp at
    /// every size, and it holds no date, so the same design is the same file.
    ///
    /// # Errors
    ///
    /// Returns [`DesignError::Width`] when a side is not 1 to 5000 mm.
    pub fn to_pdf(&self, millimetres: f64) -> Result<Vec<u8>, DesignError> {
        let (width, height, mut page) = self.page(millimetres)?;
        let mut pictures = Vec::new();
        let mut names = "";
        if let (Some(place), Some(logo)) = (self.logo_place(), &self.logo) {
            page += &(place + "/L Do\nQ\n");
            names = "/XObject<</L 5 0 R>>";
            let (w, h) = logo.pixels.dimensions();
            let head =
                format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/BitsPerComponent 8");
            let colours: Vec<u8> = logo
                .pixels
                .pixels()
                .flat_map(|p| [p.0[0], p.0[1], p.0[2]])
                .collect();
            let solid: Vec<u8> = logo.pixels.pixels().map(|p| p.0[3]).collect();
            let coloured = format!("{head}/ColorSpace/DeviceRGB/SMask 6 0 R");
            pictures.push(object(&coloured, Some(&colours)));
            pictures.push(object(
                &format!("{head}/ColorSpace/DeviceGray"),
                Some(&solid),
            ));
        }
        let title: String = self
            .title
            .encode_utf16()
            .map(|u| format!("{u:04X}"))
            .collect();
        let mut objects = vec![
            object(
                "/Type/Catalog/Pages 2 0 R/ViewerPreferences<</DisplayDocTitle true>>",
                None,
            ),
            object("/Type/Pages/Kids[3 0 R]/Count 1", None),
            object(
                &format!(
                    "/Type/Page/Parent 2 0 R/MediaBox[0 0 {width} {height}]\
                     /Contents 4 0 R/Resources<<{names}>>"
                ),
                None,
            ),
            object("", Some(page.as_bytes())),
        ];
        objects.extend(pictures);
        objects.push(object(&format!("/Title<FEFF{title}>"), None));
        Ok(file(&objects))
    }

    /// The picture as EPS, so many millimetres wide, for a printer of
    /// PostScript level 3. EPS has no clear pixels: those of a logo take the
    /// colour of the paper.
    ///
    /// # Errors
    ///
    /// Returns [`DesignError::Width`] when a side is not 1 to 5000 mm.
    pub fn to_eps(&self, millimetres: f64) -> Result<Vec<u8>, DesignError> {
        let (width, height, mut page) = self.page(millimetres)?;
        if let (Some(place), Some(logo)) = (self.logo_place(), &self.logo) {
            let (w, h) = logo.pixels.dimensions();
            let solid = logo.pixels.pixels().flat_map(|pixel| {
                let [r, g, b, a] = pixel.0.map(u32::from);
                let over = move |(c, paper): (u32, u8)| {
                    ((c * a + u32::from(paper) * (255 - a)) / 255) as u8
                };
                [r, g, b].into_iter().zip(self.paper).map(over)
            });
            let packed = compress_to_vec_zlib(&solid.collect::<Vec<u8>>(), 9);
            let _ = write!(
                page,
                "{place}/DeviceRGB setcolorspace\n<</ImageType 1/Width {w}/Height {h}\
                 /BitsPerComponent 8/Decode[0 1 0 1 0 1]/ImageMatrix[{w} 0 0 -{h} 0 {h}]\n\
                 /DataSource currentfile/ASCIIHexDecode filter/FlateDecode filter>>image\n{}>\nQ\n",
                hex(&packed)
            );
        }
        let (right, top) = (width.ceil(), height.ceil());
        let eps = format!(
            "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 {right} {top}\n\
             %%HiResBoundingBox: 0 0 {width} {height}\n%%Title: QR code\n%%LanguageLevel: 3\n\
             %%EndComments\n{WORDS}q\n{page}Q\nshowpage\n%%EOF\n"
        );
        Ok(eps.into_bytes())
    }
}
