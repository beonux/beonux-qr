// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Designs: each figure, colour and caption, whole and with room around it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::Rgba;
use qrc::design::{Artwork, Design, DesignError, Eyes, Outline, Palette};
use qrc::{Color, ModuleShape, QRCode, QrError};

const TEXT: &str = "https://example.com/play";

fn code() -> QRCode {
    QRCode::from_string(TEXT.to_string()).with_shape(ModuleShape::RoundedSquare)
}

/// The modules of a picture, dark or light, and how many stand in a row. Eleven
/// pixels make a module, and the one in the middle says what it is: dark is what is nearer
/// to black than to the paper.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // positive
fn modules(art: &Artwork) -> (usize, Vec<bool>) {
    let picture = art.to_image(art.modules_wide() as u32 * 11);
    let sum = |pixel: &Rgba<u8>| pixel.0[..3].iter().map(|c| u32::from(*c)).sum::<u32>();
    let paper = sum(picture.get_pixel(0, 0));
    let (width, height) = (picture.width() / 11, picture.height() / 11);
    let middle = |i: u32| picture.get_pixel(i % width * 11 + 5, i / width * 11 + 5);
    let dark = |i: u32| sum(middle(i)) * 4 < paper * 3;
    (width as usize, (0..width * height).map(dark).collect())
}

/// Whether a module belongs to an eye of a code or to the light ring around it,
/// but not to the lines through the middle, which a scanner seeks. Those have
/// no data, and differ where the eye and its ring are round.
fn beside_the_middle_of_an_eye(width: usize, x: usize, y: usize) -> bool {
    let near = |p: usize, from: usize| (from..from + 9).contains(&(p + 1)) && p != from + 3;
    let eyes = [(0, 0), (width - 7, 0), (0, width - 7)];
    eyes.iter().any(|eye| near(x, eye.0) && near(y, eye.1))
}

/// What a design must show of a code alone: every module, and four light ones
/// around it.
fn with_border(code: &QRCode) -> Vec<Vec<Option<bool>>> {
    let plain = code.to_qrcode();
    let light = vec![Some(false); plain.width() + 8];
    let row = |y: usize| {
        let dark = (0..plain.width()).map(|x| Some(plain[(x, y)] == Color::Dark));
        let border = [Some(false); 4];
        border.into_iter().chain(dark).chain(border).collect()
    };
    let above = vec![light; 4];
    let rows = (0..plain.width()).map(row);
    above
        .iter()
        .cloned()
        .chain(rows)
        .chain(above.clone())
        .collect()
}

/// What a figure must show of a code: every module, or `None` where a round
/// eye may differ.
fn with_round_eyes(code: &QRCode) -> Vec<Vec<Option<bool>>> {
    let plain = code.to_qrcode();
    let width = plain.width();
    let module = |x: usize, y: usize| {
        let loose = beside_the_middle_of_an_eye(width, x, y);
        (!loose).then(|| plain[(x, y)] == Color::Dark)
    };
    let row = |y: usize| (0..width).map(|x| module(x, y)).collect();
    (0..width).map(row).collect()
}

/// Whether the picture of a design holds the whole code at some place: with
/// its light border when it stands alone, and with round eyes in a figure.
fn is_whole(code: &QRCode, design: &Design) -> bool {
    let (width, seen) = modules(&code.designed(design).unwrap());
    let rows = if design.outline == Outline::None {
        with_border(code)
    } else {
        with_round_eyes(code)
    };
    let same = |(seen, wanted): (&bool, &Option<bool>)| wanted.is_none_or(|dark| dark == *seen);
    let holds = |start: usize| {
        let mut lines = rows.iter().enumerate();
        lines.all(|(y, row)| seen[start + y * width..].iter().zip(row).all(same))
    };
    let last = seen.len() / width - rows.len();
    let left = width - rows.len();
    (0..=last).any(|top| (0..=left).any(|x| holds(top * width + x)))
}

const SHAPES: [ModuleShape; 4] = [
    ModuleShape::Square,
    ModuleShape::RoundedSquare,
    ModuleShape::Circle,
    ModuleShape::Diamond,
];

/// Every figure but the b, which has a code of its own.
fn figures() -> impl Iterator<Item = (&'static str, Outline)> {
    let common = |(_, outline): &(&str, Outline)| *outline != Outline::Beonux;
    Outline::ALL.into_iter().filter(common)
}

#[test]
fn every_figure_holds_the_whole_code() {
    for (name, outline) in figures() {
        for (eye, eyes) in Eyes::ALL {
            for shape in SHAPES {
                let design = Design {
                    outline,
                    eyes,
                    modules: Some(shape),
                    caption: "Scan to play".to_string(),
                    ..Design::default()
                };
                assert!(is_whole(&code(), &design), "{name} {eye} {shape:?}");
            }
        }
    }
}

#[test]
fn a_figure_holds_the_smallest_code_and_one_with_many_small_squares() {
    for text in ["Hi".to_string(), "many words ".repeat(20)] {
        let code = QRCode::from_string(text);
        for (name, outline) in figures() {
            let design = Design {
                outline,
                ..Design::default()
            };
            assert!(is_whole(&code, &design), "{name}");
        }
    }
}

#[test]
fn a_figure_flows_unless_a_shape_is_asked_for() {
    let drawn = |shape, modules| {
        let design = Design {
            outline: Outline::Circle,
            modules,
            ..Design::default()
        };
        let code = code().with_shape(shape);
        code.designed(&design).unwrap()
    };
    use ModuleShape::{Circle, RoundedSquare, Square};
    let lines = drawn(RoundedSquare, None);
    assert_eq!(drawn(Square, None), lines);
    assert_ne!(drawn(Circle, None), lines);
    assert_ne!(drawn(Square, Some(Square)), lines);
}

#[test]
fn every_palette_shows_the_whole_code() {
    let names: Vec<_> = Palette::names().collect();
    assert_eq!(names.len(), 24);
    for name in names {
        let design = Design {
            palette: Palette::named(name).unwrap(),
            eyes: Eyes::Rounded,
            ..Design::default()
        };
        assert!(is_whole(&code(), &design), "{name}");
    }
    assert_eq!(Palette::named("beonux-plaid"), None);
}

#[test]
fn colours_that_a_scanner_cannot_tell_apart_are_refused() {
    let (black, white) = ([0; 3], [255; 3]);
    let refused = |ink, eyes, paper| {
        let palette = Palette { ink, eyes, paper };
        let design = Design {
            palette,
            ..Design::default()
        };
        code().designed(&design).err() == Some(DesignError::Contrast)
    };
    assert!(!refused(black, black, white));
    assert!(refused([255, 204, 0], black, white), "yellow modules");
    assert!(refused(black, [255, 204, 0], white), "yellow eyes");
    assert!(refused(white, white, black), "light on dark");
    // Either side of 4.5 to 1 on white.
    assert!(!refused([118; 3], black, white));
    assert!(refused([119; 3], black, white));
}

#[test]
fn a_caption_that_cannot_be_drawn_is_refused_with_its_reason() {
    let reason = |caption: &str| {
        let design = Design {
            caption: caption.to_string(),
            ..Design::default()
        };
        code().designed(&design).err().map(|e| e.to_string())
    };
    assert_eq!(reason(&"M".repeat(24)), None);
    assert_eq!(
        reason(&"M".repeat(25)).unwrap(),
        "a caption has up to 24 characters"
    );
    assert_eq!(reason("Café").unwrap(), "a caption cannot show 'é'");
    assert_eq!(reason("Scan. 15% off, today!"), None);
}

#[test]
fn a_caption_makes_the_picture_taller_and_never_wider() {
    let drawn = |caption: &str| {
        let design = Design {
            caption: caption.to_string(),
            ..Design::default()
        };
        code().designed(&design).unwrap()
    };
    let (without, short, long) = (drawn(""), drawn("Hi"), drawn("Twenty-four letters here"));
    assert_eq!(without.height_for(400), 400);
    assert!(long.height_for(400) > 400 && short.height_for(400) > long.height_for(400));
    assert!((short.modules_wide() - without.modules_wide()).abs() < f64::EPSILON);
}

#[test]
fn a_text_that_is_too_long_has_no_design() {
    let error = QRCode::new(vec![b'a'; 3000])
        .designed(&Design::default())
        .unwrap_err();
    assert_eq!(error, DesignError::Code(QrError::DataTooLong));
    assert_eq!(error.to_string(), "data too long");
    let colours = "the colours must be darker than the paper, by 4.5 to 1";
    assert_eq!(DesignError::Contrast.to_string(), colours);
}

#[test]
fn a_figure_refuses_what_a_code_alone_refuses() {
    let refused = |text: &str, caption: &str| {
        let design = Design {
            outline: Outline::Heart,
            caption: caption.to_string(),
            ..Design::default()
        };
        let code = QRCode::from_string(text.to_string());
        code.designed(&design).unwrap_err()
    };
    let long = refused(&"a".repeat(3000), "");
    assert_eq!(long, DesignError::Code(QrError::DataTooLong));
    assert_eq!(refused("text", "Café"), DesignError::Letter('é'));
}

#[test]
fn a_design_is_the_same_each_time_and_a_png_needs_a_width() {
    let design = Design {
        outline: Outline::Heart,
        eyes: Eyes::Rounded,
        ..Design::default()
    };
    let (one, two) = (
        code().designed(&design).unwrap(),
        code().designed(&design).unwrap(),
    );
    assert_eq!(one.to_svg(300), two.to_svg(300));
    assert!(one.to_png_bytes(300).unwrap().starts_with(b"\x89PNG"));
    assert!(one.to_png_bytes(0).is_err());
}

#[test]
fn an_svg_names_its_colours_and_stays_well_formed() {
    let design = Design {
        palette: Palette::named("beonux-porcelain").unwrap(),
        eyes: Eyes::Rounded,
        ..Design::default()
    };
    for shape in [ModuleShape::Diamond, ModuleShape::Square] {
        let svg = code()
            .with_shape(shape)
            .designed(&design)
            .unwrap()
            .to_svg(300);
        for part in ["width=\"300\"", "#2a2320", "#3e429a", "#fbf8f3"] {
            assert!(svg.contains(part), "{part}");
        }
        assert_eq!(svg.matches("<path").count(), svg.matches("\"/>").count());
        assert!(svg.ends_with("</svg>"));
    }
}

/// The modules of the bowl of the letter, row by row, and its width.
fn bowl(code: &QRCode, eyes: Eyes, shape: ModuleShape) -> (usize, Vec<bool>) {
    let design = Design {
        outline: Outline::Beonux,
        eyes,
        modules: Some(shape),
        ..Design::default()
    };
    let (width, seen) = modules(&code.designed(&design).unwrap());
    let side = width - 8;
    let rows = seen.chunks(width).rev().skip(4).take(side);
    let mut rows: Vec<&[bool]> = rows.map(|row| &row[4..width - 4]).collect();
    rows.reverse();
    (side, rows.concat())
}

#[test]
fn the_letter_b_is_a_code_with_an_empty_hole() {
    for shape in SHAPES {
        for (_, eyes) in Eyes::ALL {
            let code = QRCode::from_string("https://beonux.com".into());
            let (side, dark) = bowl(&code, eyes, shape);
            assert_eq!((side, dark.len()), (33, 33 * 33));
            let empty = (12..21).all(|y| (8..25).all(|x| !dark[y * side + x]));
            assert!(empty, "{shape:?}");
            // Upside down: the corner without an eye is below the stem. A line
            // through the middle of an eye is 1, 1, 3, 1 and 1 modules long.
            let line = [true, false, true, true, true, false, true];
            for (left, top, eye) in [(26, 0, true), (0, 26, true), (26, 26, true), (0, 0, false)] {
                let across = (0..7).map(|i| dark[(top + 3) * side + left + i]);
                let down = (0..7).map(|i| dark[(top + i) * side + left + 3]);
                assert_eq!(across.eq(line) && down.eq(line), eye, "{left}, {top}");
            }
            // The outer corners of the eyes are there. With round ones, as in the
            // mark, neither `rqrr` nor an iPhone found the code.
            for corner in [side - 1, side * (side - 1), side * side - 1] {
                assert!(dark[corner]);
            }
        }
    }
}

#[test]
fn the_letter_b_takes_an_address_and_refuses_what_is_too_long() {
    let design = Design {
        outline: Outline::Beonux,
        caption: "Meet Beonux".to_string(),
        ..Design::default()
    };
    let drawn = |text: &str| QRCode::from_string(text.to_string()).designed(&design);
    for text in [
        "",
        "21 letters, no longer",
        "https://a-shop.beonux.example",
        "https://qr.beonux.com",
        "https://beonux.com/app",
    ] {
        assert!(drawn(text).is_ok(), "{text}");
    }
    for text in [
        "just over 21 letters..",
        "https://our-shops.beonux.example",
        "ftp://files.beonux.com",
        "https://name@beonux.com",
        "https://beonux.com/a/long/path/to/a/page",
    ] {
        let error = drawn(text).unwrap_err();
        assert_eq!(error, DesignError::LongText, "{text}");
        assert!(error.to_string().contains("21 characters"));
    }
}

#[test]
fn a_micro_code_has_one_eye_and_is_no_figure() {
    let wishes = qrc::Wishes {
        micro: true,
        ..qrc::Wishes::default()
    };
    let code = QRCode::from_string("12345".to_string()).with_wishes(wishes);
    let modules = code.to_qrcode();
    let (side, pixels) = (modules.width() as u32, 10);
    let picture = code.designed(&Design::default()).unwrap();
    let image = picture.to_image((side + 12) * pixels);
    for shape in [ModuleShape::Square, ModuleShape::Diamond] {
        let drawn = code.clone().with_shape(shape).to_png((side + 8) * pixels);
        for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
            let dark = modules[(x as usize, y as usize)] == qrc::Color::Dark;
            let middle = |border| ((x + border) * pixels + 5, (y + border) * pixels + 5);
            let (a, b) = (middle(6), middle(4));
            assert_eq!(image.get_pixel(a.0, a.1).0[0] < 128, dark, "{x} {y}");
            assert_eq!(drawn.get_pixel(b.0, b.1).0[0] < 128, dark, "{x} {y}");
        }
    }
    for (_, outline) in Outline::ALL
        .into_iter()
        .filter(|(_, o)| *o != Outline::None)
    {
        let design = Design {
            outline,
            ..Design::default()
        };
        assert_eq!(code.designed(&design), Err(DesignError::Micro));
    }
    assert_eq!(
        DesignError::Micro.to_string(),
        "a Micro QR code has no room for a figure or a logo"
    );
}
