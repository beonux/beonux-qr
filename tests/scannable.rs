// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a scanner needs, and what went wrong up to 0.0.8.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{ImageBuffer, Rgba, RgbaImage};
use qrc::{Color, ModuleShape, QRCode, QrCode};

const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const BLACK: Rgba<u8> = Rgba([0, 0, 0, 255]);
const SHAPES: [ModuleShape; 4] = [
    ModuleShape::Square,
    ModuleShape::RoundedSquare,
    ModuleShape::Circle,
    ModuleShape::Diamond,
];

fn code(shape: ModuleShape) -> (QRCode, QrCode) {
    let qr = QRCode::from_string("https://qrclib.com".to_string()).with_shape(shape);
    let modules = qr.to_qrcode();
    (qr, modules)
}

/// Every picture has four light modules on each side.
#[test]
fn the_quiet_zone_is_there() {
    for shape in SHAPES {
        let (qr, modules) = code(shape);
        let side = modules.width() as u32 + 8;
        let picture = qr.to_png(side * 5);
        for (x, y, pixel) in picture.enumerate_pixels() {
            let inside = |p: u32| (4..side - 4).contains(&(p / 5));
            if !inside(x) || !inside(y) {
                assert_eq!(*pixel, WHITE, "{shape:?} at {x}, {y}");
            }
        }
        assert_eq!(*picture.get_pixel(20, 20), BLACK, "the code begins there");
    }
}

/// The middle of every module has the colour of the module, in each shape
/// and at sizes that are no multiple of the code.
#[test]
fn a_scanner_sees_every_module() {
    for shape in SHAPES {
        let (qr, modules) = code(shape);
        let side = modules.width() + 8;
        for size in [100u32, 137, 200, 512] {
            let picture = qr.to_png(size);
            let middle = |m: usize| ((m + 4) as u32 * 2 + 1) * size / (2 * side as u32);
            for y in 0..modules.width() {
                for x in 0..modules.width() {
                    let expected = match modules[(x, y)] {
                        Color::Dark => BLACK,
                        Color::Light => WHITE,
                    };
                    let seen = *picture.get_pixel(middle(x), middle(y));
                    assert_eq!(seen, expected, "{shape:?} {size} at {x}, {y}");
                }
            }
        }
    }
}

/// The finder patterns are solid in every shape: dark in the outer corner.
#[test]
fn finder_patterns_stay_solid() {
    for shape in SHAPES {
        let (qr, modules) = code(shape);
        let far = (modules.width() as u32 + 4) * 10 - 1;
        let picture = qr.to_png((modules.width() as u32 + 8) * 10);
        for (x, y) in [(40, 40), (far, 40), (40, far)] {
            assert_eq!(*picture.get_pixel(x, y), BLACK, "{shape:?} at {x}, {y}");
        }
    }
}

#[test]
fn a_combined_picture_holds_every_code() {
    let codes = QRCode::from_strings(vec!["a".into(), "Z".repeat(300)]);
    let strip = QRCode::combined(&codes).unwrap();
    let sides: Vec<u32> = codes
        .iter()
        .map(|c| (c.to_qrcode().width() as u32 + 8) * 10)
        .collect();
    assert_eq!(strip.dimensions(), (sides[0] + sides[1], sides[1]));
    assert_eq!(*strip.get_pixel(40, 40), BLACK);
    assert_eq!(*strip.get_pixel(sides[0] + 40, 40), BLACK);
    assert_eq!(*strip.get_pixel(sides[0] - 1, sides[1] - 1), WHITE);
}

#[test]
fn a_watermark_larger_than_the_picture_is_cut_off() {
    let mut picture: RgbaImage = ImageBuffer::from_pixel(10, 10, WHITE);
    let mark = ImageBuffer::from_pixel(20, 30, Rgba([200, 0, 0, 255]));
    QRCode::add_image_watermark(&mut picture, &mark);
    assert!(picture.pixels().all(|p| *p == Rgba([200, 0, 0, 255])));
}

#[test]
fn a_half_transparent_watermark_is_mixed() {
    let mut picture: RgbaImage = ImageBuffer::from_pixel(4, 4, WHITE);
    let mark = ImageBuffer::from_pixel(1, 1, Rgba([0, 0, 0, 51]));
    QRCode::add_image_watermark(&mut picture, &mark);
    assert_eq!(*picture.get_pixel(3, 3), Rgba([204, 204, 204, 255]));
    assert_eq!(*picture.get_pixel(2, 3), WHITE);
}

/// The picture in SVG has the same modules as the code.
#[test]
fn svg_draws_each_dark_module_once() {
    for shape in SHAPES {
        let (qr, modules) = code(shape);
        let svg = qr.to_svg(300);
        let runs: usize = svg
            .split("1h-")
            .skip(1)
            .filter_map(|s| s.split('z').next()?.parse::<usize>().ok())
            .sum();
        let single = ["<circle", "<rect", "l.5 .5"].map(|s| svg.matches(s).count());
        let dark = (0..modules.width().pow(2))
            .filter(|i| modules[(i % modules.width(), i / modules.width())] == Color::Dark)
            .count();
        assert_eq!(runs + single.iter().sum::<usize>(), dark, "{shape:?}");
    }
}

/// Each character on the terminal stands for two modules, one above the other.
#[test]
fn the_terminal_shows_every_module() {
    let (qr, modules) = code(ModuleShape::Square);
    let side = modules.width() + 8;
    let text = qr.to_terminal();
    let lines = text.lines().map(|l| {
        let l = l.strip_prefix("\x1b[38;2;0;0;0;48;2;255;255;255m").unwrap();
        l.strip_suffix("\x1b[0m").unwrap().chars()
    });
    let rows: Vec<Vec<bool>> = lines
        .flat_map(|l| {
            let upper = l.clone().map(|c| "█▀".contains(c)).collect();
            [upper, l.map(|c| "█▄".contains(c)).collect()]
        })
        .collect();
    assert_eq!(rows.len(), side + 1, "an odd number of rows, filled up");
    for (y, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), side);
        for (x, dark) in row.iter().enumerate() {
            let inside = (4..side - 4).contains(&x) && (4..side - 4).contains(&y);
            assert_eq!(*dark, inside && modules[(x - 4, y - 4)] == Color::Dark);
        }
    }
}
