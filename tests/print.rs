// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! PDF and EPS: their structure, their size on paper, and the same shapes as
//! the SVG.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{Rgba, RgbaImage};
use qrc::design::{Design, DesignError, Eyes, Logo, Outline};
use qrc::{ModuleShape, QRCode};
use std::io::Cursor;

fn code() -> QRCode {
    QRCode::from_string("https://example.com/print".to_string())
}

fn logo() -> Logo {
    let mut file = Cursor::new(Vec::new());
    let picture = RgbaImage::from_fn(40, 20, |x, _| {
        Rgba([200, 0, 0, if x < 20 { 255 } else { 0 }])
    });
    picture
        .write_to(&mut file, image::ImageFormat::Png)
        .unwrap();
    Logo::new(file.get_ref()).unwrap()
}

fn find(all: &[u8], wanted: &[u8]) -> Option<usize> {
    all.windows(wanted.len()).position(|w| w == wanted)
}

/// The drawing inside a PDF, as its operators.
fn drawing(pdf: &[u8]) -> String {
    let at = find(pdf, b"4 0 obj").unwrap();
    let start = at + find(&pdf[at..], b"stream\n").unwrap() + 7;
    let end = start + find(&pdf[start..], b"\nendstream").unwrap();
    let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(&pdf[start..end]).unwrap();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn a_pdf_says_where_each_of_its_parts_lies() {
    for logo in [None, Some(logo())] {
        let design = Design {
            logo,
            ..Design::default()
        };
        let pdf = code().designed(&design).unwrap().to_pdf(30.0).unwrap();
        assert!(pdf.starts_with(b"%PDF-1.7\n") && pdf.ends_with(b"%%EOF\n"));
        let text = String::from_utf8_lossy(&pdf[pdf.len() - 1200..]).into_owned();
        let start: usize = text
            .split("startxref\n")
            .nth(1)
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(pdf[start..].starts_with(b"xref\n0 "));
        let table = String::from_utf8(pdf[start..].to_vec()).unwrap();
        let places = table.lines().filter(|line| line.ends_with(" 00000 n "));
        let mut count = 0;
        for (place, number) in places.zip(1..) {
            let at: usize = place[..10].parse().unwrap();
            assert!(pdf[at..].starts_with(format!("{number} 0 obj\n").as_bytes()));
            count = number;
        }
        assert!(table.contains(&format!("/Size {}", count + 1)));
        assert_eq!(count, if design.logo.is_some() { 7 } else { 5 });
    }
}

#[test]
fn a_print_is_as_wide_as_asked_in_millimetres() {
    let picture = code().designed(&Design::default()).unwrap();
    // 25.4 mm are an inch, and an inch is 72 points.
    let pdf = picture.to_pdf(25.4).unwrap();
    assert!(find(&pdf, b"/MediaBox[0 0 72 72]").is_some());
    let eps = String::from_utf8(picture.to_eps(25.4).unwrap()).unwrap();
    assert!(eps.contains("%%BoundingBox: 0 0 72 72\n%%HiResBoundingBox: 0 0 72 72\n"));
    for wrong in [0.0, 0.99, -5.0, 5001.0, f64::NAN, f64::INFINITY] {
        assert_eq!(picture.to_pdf(wrong), Err(DesignError::Width));
        assert_eq!(picture.to_eps(wrong), Err(DesignError::Width));
    }
    let tall = Design {
        outline: Outline::Beonux,
        ..Design::default()
    };
    let tall = QRCode::from_string("b.ux".to_string())
        .designed(&tall)
        .unwrap();
    assert_eq!(
        tall.to_pdf(5000.0),
        Err(DesignError::Width),
        "it is higher than wide"
    );
}

#[test]
fn a_print_has_every_shape_of_the_svg() {
    let shapes = [
        ModuleShape::Square,
        ModuleShape::RoundedSquare,
        ModuleShape::Circle,
        ModuleShape::Diamond,
    ];
    for (_, outline) in Outline::ALL {
        for (shape, eyes) in shapes
            .into_iter()
            .zip([Eyes::Square, Eyes::Rounded].into_iter().cycle())
        {
            let design = Design {
                outline,
                eyes,
                modules: Some(shape),
                caption: "Scan me".to_string(),
                ..Design::default()
            };
            let picture = QRCode::from_string("b.ux".to_string())
                .designed(&design)
                .unwrap();
            let svg = picture.to_svg(100);
            let drawn = drawing(&picture.to_pdf(50.0).unwrap());
            let paths = drawn.lines().filter(|line| line.ends_with(" m")).count();
            let inside = svg
                .split(" d=\"")
                .skip(1)
                .map(|d| d.split('"').next().unwrap());
            assert_eq!(paths, inside.map(|d| d.matches('M').count()).sum::<usize>());
            let colours = drawn.lines().filter(|line| line.ends_with(" rg")).count();
            assert_eq!(colours, svg.matches("fill=").count());
            let eps = String::from_utf8(picture.to_eps(50.0).unwrap()).unwrap();
            assert!(eps.contains(&drawn), "both hold the same drawing");
            assert!(eps.lines().all(|line| line.len() < 255));
        }
    }
}

#[test]
fn a_print_holds_its_logo_and_its_title_but_no_date() {
    let design = Design {
        logo: Some(logo()),
        title: "Menü (today)".to_string(),
        ..Design::default()
    };
    let picture = code().designed(&design).unwrap();
    let pdf = picture.to_pdf(40.0).unwrap();
    assert!(find(&pdf, b"/Title<FEFF004D0065006E00FC0020").is_some());
    assert!(find(&pdf, b"/SMask 6 0 R").is_some() && find(&pdf, b"Date").is_none());
    assert!(drawing(&pdf).ends_with("/L Do\nQ\n"));
    assert_eq!(pdf, picture.to_pdf(40.0).unwrap());
    let eps = String::from_utf8(picture.to_eps(40.0).unwrap()).unwrap();
    assert!(eps.contains("/Width 40/Height 20") && !eps.contains("today"));
    let clear = Design {
        transparent: true,
        ..Design::default()
    };
    let picture = code().designed(&clear).unwrap();
    assert!(!drawing(&picture.to_pdf(40.0).unwrap()).contains("1 1 1 rg"));
}
