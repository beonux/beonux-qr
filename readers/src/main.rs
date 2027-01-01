// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Codes of every kind, read by a reader that is not ours, clean and damaged.
//!
//! `make readers` prints how many of each kind were read, and fails when one
//! number is below its floor. A floor only rises.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{imageops, DynamicImage, GrayImage, ImageFormat, Luma, Rgba, RgbaImage};
use qrc::design::{Design, Eyes, Logo, Outline, Palette};
use qrc::{EcLevel, ModuleShape, QRCode, Wishes};
use std::io::Cursor;
use std::process::ExitCode;

/// The width of each picture, in pixels.
const SIZE: u32 = 600;

const TEXTS: [&str; 3] = [
    "https://beonux.com/download",
    "WIFI:T:WPA;S:Cafe Beonux;P:correct-horse-9281;;",
    "https://id.gs1.org/01/09506000134352/10/ABC123?17=271231",
];

/// Texts that fit in the b of Beonux, whose level is always L.
const SHORT: [&str; 6] = [
    "https://beonux.com",
    "https://beonux.com/qr",
    "https://qr.beonux.com",
    "https://docs.beonux.com",
    "https://beonux.com/app",
    "Meet Beonux",
];

/// What a picture goes through on its way to the reader.
type Harm = fn(&GrayImage) -> GrayImage;

const HARMS: [(&str, Harm); 6] = [
    ("clean", GrayImage::clone),
    ("blurred", |picture| imageops::blur(picture, 1.2)),
    ("half", |picture| {
        let (width, height) = (picture.width() / 2, picture.height() / 2);
        imageops::resize(picture, width, height, imageops::FilterType::Triangle)
    }),
    ("turned", turned),
    ("noise", noisy),
    ("shadow", shaded),
];

/// Twelve degrees, on white.
fn turned(picture: &GrayImage) -> GrayImage {
    let (sin, cos) = 12_f32.to_radians().sin_cos();
    let (width, height) = (picture.width() as f32, picture.height() as f32);
    let side = width.max(height) * 1.25;
    GrayImage::from_fn(side as u32, side as u32, |x, y| {
        let (a, b) = (x as f32 - side / 2.0, y as f32 - side / 2.0);
        let (u, v) = (
            a * cos + b * sin + width / 2.0,
            b * cos - a * sin + height / 2.0,
        );
        let inside = (0.0..width).contains(&u) && (0.0..height).contains(&v);
        inside
            .then(|| *picture.get_pixel(u as u32, v as u32))
            .unwrap_or(Luma([255]))
    })
}

/// Each pixel up to 60 steps of 255 lighter or darker, the same each time.
fn noisy(picture: &GrayImage) -> GrayImage {
    let (mut picture, mut state) = (picture.clone(), 7_u32);
    for pixel in picture.pixels_mut() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        pixel.0[0] = (i32::from(pixel.0[0]) + (state % 121) as i32 - 60).clamp(0, 255) as u8;
    }
    picture
}

/// A third of the light at the left, all of it at the right.
fn shaded(picture: &GrayImage) -> GrayImage {
    let (mut picture, width) = (picture.clone(), picture.width() as f32);
    for (x, _, pixel) in picture.enumerate_pixels_mut() {
        pixel.0[0] = (f32::from(pixel.0[0]) * (0.35 + 0.65 * x as f32 / width)) as u8;
    }
    picture
}

fn read(picture: &GrayImage) -> Option<String> {
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    let pixel = |x, y| picture.get_pixel(x as u32, y as u32).0[0];
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(width, height, pixel);
    let found = prepared.detect_grids();
    found
        .iter()
        .find_map(|code| code.decode().ok().map(|(_, text)| text))
}

/// A row of the table: a name, the designs, the wishes, and how many of the
/// codes must be read after each harm.
struct Kind {
    name: &'static str,
    designs: Vec<Design>,
    codes: Vec<(&'static str, EcLevel)>,
    wishes: Wishes,
    floors: [usize; HARMS.len()],
}

fn logo() -> Logo {
    let red = RgbaImage::from_pixel(60, 60, Rgba([200, 30, 30, 255]));
    let mut file = Cursor::new(Vec::new());
    red.write_to(&mut file, ImageFormat::Png)
        .expect("memory takes every byte");
    Logo::new(file.get_ref()).expect("a small PNG")
}

/// Modules of this shape, with square eyes and with round ones.
fn shaped(shape: ModuleShape) -> Vec<Design> {
    let design = |eyes| Design {
        eyes,
        modules: Some(shape),
        ..Design::default()
    };
    [Eyes::Square, Eyes::Rounded].map(design).to_vec()
}

fn figure(outline: Outline) -> Design {
    Design {
        outline,
        ..Design::default()
    }
}

fn coloured(palette: Palette) -> Design {
    Design {
        palette,
        ..Design::default()
    }
}

fn kinds() -> Vec<Kind> {
    let levels = [EcLevel::L, EcLevel::H];
    let codes = TEXTS.map(|text| levels.map(|level| (text, level))).concat();
    let kind = |name, designs, floors| Kind {
        name,
        designs,
        codes: codes.clone(),
        wishes: Wishes::default(),
        floors,
    };
    let colours = Palette::names().filter_map(Palette::named);
    let logos = [ModuleShape::Square, ModuleShape::Circle].map(|shape| Design {
        logo: Some(logo()),
        modules: Some(shape),
        ..Design::default()
    });
    let mut large = kind(
        "version 7 or more",
        shaped(ModuleShape::Square),
        [12, 12, 12, 12, 12, 0],
    );
    large.wishes.least_version = 7;
    let figures = Outline::ALL.map(|(_, outline)| outline).into_iter();
    let figures = figures.filter(|outline| !matches!(outline, Outline::None | Outline::Beonux));
    let figures = figures.map(figure).collect();
    let mut letter = kind("the b", vec![figure(Outline::Beonux)], [6, 6, 6, 6, 1, 6]);
    letter.codes = SHORT.map(|text| (text, EcLevel::L)).to_vec();
    vec![
        kind(
            "square",
            shaped(ModuleShape::Square),
            [12, 12, 12, 12, 8, 8],
        ),
        kind(
            "rounded",
            shaped(ModuleShape::RoundedSquare),
            [12, 12, 12, 12, 8, 8],
        ),
        kind(
            "circle",
            shaped(ModuleShape::Circle),
            [12, 12, 12, 12, 6, 8],
        ),
        kind(
            "diamond",
            shaped(ModuleShape::Diamond),
            [12, 12, 12, 10, 0, 8],
        ),
        kind(
            "every palette",
            colours.map(coloured).collect(),
            [144, 144, 144, 144, 4, 96],
        ),
        kind("with a logo", logos.to_vec(), [12, 12, 12, 12, 12, 6]),
        large,
        kind("five figures", figures, [30; 6]),
        letter,
    ]
}

impl Kind {
    /// The pictures of this kind, each with its text.
    fn pictures(&self) -> Vec<(GrayImage, &'static str)> {
        let draw = |design: &Design, text: &'static str, level| {
            let code = QRCode::from_string(text.to_string())
                .with_ec_level(level)
                .with_wishes(self.wishes);
            let picture = code.designed(design).expect("a short text").to_image(SIZE);
            (DynamicImage::from(picture).to_luma8(), text)
        };
        let all = self.designs.iter().flat_map(|design| {
            let codes = self.codes.iter();
            codes.map(|(text, level)| draw(design, text, *level))
        });
        all.collect()
    }

    /// How many were read after each harm, and of how many.
    fn read(&self) -> ([usize; HARMS.len()], usize) {
        let pictures = self.pictures();
        let count = HARMS.map(|(_, harm)| {
            let right = |(picture, text): &&(GrayImage, &str)| {
                // The b may write the host of an address in capitals.
                read(&harm(picture)).is_some_and(|read| read.eq_ignore_ascii_case(text))
            };
            pictures.iter().filter(right).count()
        });
        (count, pictures.len())
    }
}

fn main() -> ExitCode {
    let heads = HARMS.map(|(name, _)| format!("{name:>9}")).concat();
    println!("{:<18}{:>6}{heads}", "read by rqrr", "codes");
    let mut worse = false;
    for kind in kinds() {
        let (count, all) = kind.read();
        let cells = count.map(|n| format!("{n:>9}")).concat();
        println!("{:<18}{all:>6}{cells}", kind.name);
        for ((n, floor), (harm, _)) in count.iter().zip(kind.floors).zip(HARMS) {
            if *n < floor {
                println!("  {harm}: {n} read, and {floor} were read before");
                worse = true;
            } else if *n > floor {
                println!("  {harm}: raise the floor from {floor} to {n}");
            }
        }
    }
    ExitCode::from(u8::from(worse))
}
