// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Logos, clear grounds, and what a screen reader says.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use qrc::design::{Artwork, Design, DesignError, Logo, Outline};
use qrc::{EcLevel, QRCode, Wishes};
use std::io::Cursor;

fn file(picture: RgbaImage, format: ImageFormat) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    let picture = DynamicImage::from(picture);
    let picture = if format == ImageFormat::Jpeg {
        picture.to_rgb8().into()
    } else {
        picture
    };
    picture.write_to(&mut file, format).unwrap();
    file.into_inner()
}

fn red(width: u32, height: u32) -> Vec<u8> {
    file(
        RgbaImage::from_pixel(width, height, Rgba([255, 0, 0, 255])),
        ImageFormat::Png,
    )
}

fn with(text: &str, level: EcLevel, design: &Design) -> Result<Artwork, DesignError> {
    let code = QRCode::from_string(text.to_string()).with_ec_level(level);
    code.designed(design)
}

fn design(logo: &[u8]) -> Design {
    Design {
        logo: Some(Logo::new(logo).unwrap()),
        ..Design::default()
    }
}

/// The box around every red pixel: left, top, right, low.
fn red_box(picture: &RgbaImage) -> [u32; 4] {
    let red = |p: &Rgba<u8>| p.0[0] > 200 && p.0[1] < 50;
    let all = picture.enumerate_pixels().filter(|(_, _, p)| red(p));
    all.fold([u32::MAX, u32::MAX, 0, 0], |[l, t, r, b], (x, y, _)| {
        [l.min(x), t.min(y), r.max(x), b.max(y)]
    })
}

#[test]
fn a_logo_lies_in_the_middle_with_light_around_it() {
    for (width, height) in [(30, 30), (60, 20), (10, 90), (1, 1), (4096, 2)] {
        let art = with(
            "https://example.com",
            EcLevel::M,
            &design(&red(width, height)),
        )
        .unwrap();
        let side = art.modules_wide() as u32;
        let picture = art.to_image(side * 20);
        let [left, top, right, low] = red_box(&picture);
        assert!((left..=right).contains(&(side * 10)) && (top..=low).contains(&(side * 10)));
        let long = (right - left).max(low - top);
        assert!(long < (side - 12) * 20 / 4, "a quarter at most");
        // Around it nothing dark comes nearer than half a module.
        for (x, y) in (left - 9..right + 9).flat_map(|x| [(x, top - 9), (x, low + 9)]) {
            assert_eq!(
                picture.get_pixel(x, y).0,
                [255; 4],
                "{width} {height}: {x} {y}"
            );
        }
    }
}

#[test]
fn a_code_grows_until_it_can_do_without_what_a_logo_hides() {
    let logo = design(&red(20, 20));
    let plain = with("https://example.com", EcLevel::L, &Design::default()).unwrap();
    let carrying = with("https://example.com", EcLevel::L, &logo).unwrap();
    assert!(carrying.modules_wide() >= plain.modules_wide());
    let most = |level| {
        "9".repeat(match level {
            EcLevel::L => 7089,
            _ => 3057,
        })
    };
    assert_eq!(
        with(&most(EcLevel::L), EcLevel::L, &logo),
        Err(DesignError::LogoRoom)
    );
    assert!(with(&"9".repeat(2500), EcLevel::L, &logo).is_ok());
    assert!(matches!(
        with(&"9".repeat(8000), EcLevel::L, &logo),
        Err(DesignError::Code(_))
    ));
}

#[test]
fn a_file_that_is_no_picture_of_a_fair_size_is_refused() {
    let good = red(8, 8);
    let gif = file(RgbaImage::new(4, 4), ImageFormat::Gif);
    for bad in [
        &b""[..],
        b"text",
        &good[..40],
        &good[..good.len() - 20],
        &gif,
        &red(4097, 1),
        &vec![0; (4 << 20) + 1],
    ] {
        assert_eq!(Logo::new(bad), Err(DesignError::Logo));
    }
    let photo = file(
        RgbaImage::from_pixel(8, 8, Rgba([0, 0, 255, 255])),
        ImageFormat::Jpeg,
    );
    assert_eq!(format!("{:?}", Logo::new(&photo).unwrap()), "Logo(8 by 8)");
    assert_eq!(
        format!("{:?}", Logo::new(&red(4096, 1024)).unwrap()),
        "Logo(512 by 128)"
    );
}

#[test]
fn a_figure_and_a_micro_code_take_no_logo() {
    let mut design = design(&red(8, 8));
    let wishes = Wishes {
        micro: true,
        ..Wishes::default()
    };
    let micro = QRCode::from_string("12345".to_string()).with_wishes(wishes);
    assert_eq!(micro.designed(&design), Err(DesignError::Micro));
    design.outline = Outline::Heart;
    assert_eq!(
        with("text", EcLevel::M, &design),
        Err(DesignError::LogoInFigure)
    );
    let errors = [
        DesignError::Logo,
        DesignError::LogoInFigure,
        DesignError::LogoRoom,
        DesignError::Width,
    ];
    let said = errors.map(|e| e.to_string());
    assert!(said[..3].iter().all(|s| s.contains("logo")) && said[3].contains("5000 mm"));
}

#[test]
fn a_clear_ground_is_not_painted() {
    let clear = Design {
        transparent: true,
        ..Design::default()
    };
    let (art, solid) = (
        with("text", EcLevel::M, &clear).unwrap(),
        with("text", EcLevel::M, &Design::default()).unwrap(),
    );
    let side = art.modules_wide() as u32 * 7;
    for (a, b) in art
        .to_image(side)
        .pixels()
        .zip(solid.to_image(side).pixels())
    {
        // On white both are the same, to the last step of a byte.
        let on_white = 255 - a.0[3];
        assert!(a.0[3] == 0 || a.0[..3] == [0; 3]);
        assert!(on_white.abs_diff(b.0[0]) <= 1, "{a:?} {b:?}");
    }
    assert_eq!(
        art.to_image(side).get_pixel(6 * 7 + 10, 6 * 7 + 10).0[3],
        0,
        "in the ring of an eye"
    );
    assert!(!art.to_svg(200).contains("#ffffff") && solid.to_svg(200).contains("#ffffff"));
}

#[test]
fn a_picture_has_a_name_for_a_screen_reader_and_never_its_text() {
    let named = |design: &Design| with("secret", EcLevel::M, design).unwrap().to_svg(99);
    let plain = QRCode::from_string("secret".to_string()).to_svg(99);
    for svg in [plain, named(&Design::default())] {
        assert!(svg.contains("role=\"img\"><title>QR code</title>") && !svg.contains("secret"));
    }
    let mut design = Design {
        caption: "Scan me".to_string(),
        ..Design::default()
    };
    assert!(named(&design).contains("<title>Scan me</title>"));
    design.title = "Wi-Fi <guest> & more\n\u{1}\u{FFFF}".to_string();
    assert!(named(&design).contains("<title>Wi-Fi &lt;guest&gt; &amp; more  </title>"));
}

#[test]
fn an_svg_carries_its_logo_as_base64() {
    let art = with("text", EcLevel::M, &design(&red(3, 2)))
        .unwrap()
        .to_svg(300);
    let text = art
        .split("base64,")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::new();
    for four in text.as_bytes().chunks(4) {
        let value = |b: &u8| letters.iter().position(|l| l == b).unwrap_or(0) as u32;
        let all = four.iter().fold(0, |sum, b| sum << 6 | value(b));
        let end = 4 - four.iter().filter(|b| **b == b'=').count();
        bytes.extend(&all.to_be_bytes()[1..end]);
    }
    let read = image::load_from_memory(&bytes).unwrap().to_rgba8();
    assert_eq!(
        (read.dimensions(), read.get_pixel(0, 0).0),
        ((3, 2), [255, 0, 0, 255])
    );
}
