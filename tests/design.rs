// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Designs: each figure, colour and caption, whole and with room around it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::Rgba;
use qrc::design::{Design, DesignError, Eyes, Outline, Palette};
use qrc::{Color, ModuleShape, QRCode, QrError};

const TEXT: &str = "https://example.com/play";

fn code() -> QRCode {
    QRCode::from_string(TEXT.to_string()).with_shape(ModuleShape::RoundedSquare)
}

/// Whether the picture of a design holds the whole code, with four light
/// modules around it, at some place. A point is dark when it is nearer to
/// black than to the paper.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)] // below ten thousand
fn is_whole(shape: ModuleShape, design: &Design) -> bool {
    let code = code().with_shape(shape);
    let (plain, art) = (code.to_qrcode(), code.designed(design).unwrap());
    let side = plain.width() + 8;
    // Ten pixels for a module: its middle says what it is.
    let picture = art.to_image(art.modules_wide() as u32 * 10);
    let sum = |pixel: &Rgba<u8>| pixel.0[..3].iter().map(|c| u32::from(*c)).sum::<u32>();
    let paper = sum(picture.get_pixel(0, 0));
    let dark = |x: usize, y: usize| {
        let pixel = picture.get_pixel((x * 10 + 5) as u32, (y * 10 + 5) as u32);
        sum(pixel) * 4 < paper * 3
    };
    let expected = |x: usize, y: usize| {
        let inside = |p: usize| (4..side - 4).contains(&p);
        inside(x) && inside(y) && plain[(x - 4, y - 4)] == Color::Dark
    };
    let at = |left: usize, top: usize| {
        let mut modules = (0..side * side).map(|i| (i % side, i / side));
        modules.all(|(x, y)| dark(left + x, top + y) == expected(x, y))
    };
    let (width, height) = (
        picture.width() as usize / 10,
        picture.height() as usize / 10,
    );
    (0..=height - side).any(|top| (0..=width - side).any(|left| at(left, top)))
}

#[test]
fn every_figure_holds_the_whole_code_and_its_quiet_zone() {
    use ModuleShape::{Circle, Diamond, RoundedSquare, Square};
    for (name, outline) in Outline::ALL {
        for (eye, eyes) in Eyes::ALL {
            for shape in [Square, RoundedSquare, Circle, Diamond] {
                let design = Design {
                    outline,
                    eyes,
                    caption: "Scan to play".to_string(),
                    ..Design::default()
                };
                assert!(is_whole(shape, &design), "{name} {eye} {shape:?}");
            }
        }
    }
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
        assert!(is_whole(ModuleShape::Square, &design), "{name}");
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
