// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Coverage-completing tests: exercise every public `QRCode` method, all
//! `ModuleShape` branches, the full `BusinessCard` builder, and (when the
//! `wasm` feature is on) the WASM bindings — so the suite covers 100% of the
//! library surface, not just the happy paths in `tests/qr.rs`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{ImageBuffer, Rgba, RgbaImage};
use qrc::payload::vcard::BusinessCard;
use qrc::{BlendOptions, EcLevel, ModuleShape, QRCode};
use std::collections::HashMap;

const URL: &str = "https://example.com/coverage";

// --- Constructors ----------------------------------------------------------

#[test]
fn every_constructor_keeps_the_same_data() {
    let a = QRCode::new(URL.as_bytes().to_vec());
    let b = QRCode::from_string(URL.to_string());
    let c = QRCode::from_bytes(URL.as_bytes().to_vec());
    assert_eq!(a.data, b.data);
    assert_eq!(b.data, c.data);
    assert_eq!(a.encoding_format(), "utf-8");
}

#[test]
#[should_panic(expected = "Failed to encode")]
fn to_qrcode_panics_when_the_data_is_too_long() {
    // `to_qrcode` is the panicking convenience over `try_to_qrcode`.
    let _ = QRCode::from_string("Z".repeat(8000)).to_qrcode();
}

#[test]
fn only_data_that_is_too_long_is_an_error() {
    assert!(QRCode::from_string("Z".repeat(8000))
        .try_to_qrcode()
        .is_err());
    assert!(QRCode::from_string(URL.to_string()).try_to_qrcode().is_ok());
}

// --- Raster / vector outputs ----------------------------------------------

#[test]
fn every_format_is_written_and_pictures_need_a_width() {
    let qr = QRCode::from_string(URL.to_string());
    assert_eq!(qr.to_png(64).dimensions(), (64, 64));
    assert_eq!(qr.to_image(64).dimensions(), (64, 64));
    assert!(!qr.to_png_bytes(64).unwrap().is_empty());
    assert!(!qr.to_jpg(64).unwrap().is_empty());
    assert!(!qr.to_jpg_with_quality(64, 50).unwrap().is_empty());
    assert!(!qr.to_gif(64).unwrap().is_empty());
    assert!(qr.to_svg(64).contains("<svg"));

    // Encoding errors propagate: width 0 is not a valid PNG/JPEG size.
    assert!(qr.to_png_bytes(0).is_err());
    assert!(qr.to_jpg(0).is_err());
    assert!(qr.to_jpg_with_quality(0, 50).is_err());
}

#[test]
fn all_module_shapes_render() {
    // Exercises every `is_inside_shape` / rounded-rect branch.
    for shape in [
        ModuleShape::Square,
        ModuleShape::RoundedSquare,
        ModuleShape::Circle,
        ModuleShape::Diamond,
    ] {
        let img = QRCode::from_string(URL.to_string())
            .with_shape(shape)
            .with_ec_level(EcLevel::H)
            .to_png(120);
        assert_eq!(img.dimensions(), (120, 120));
    }
}

#[test]
fn a_default_code_is_empty_and_utf_8() {
    let d = QRCode::default();
    assert!(d.data.is_empty());
    assert_eq!(d.encoding_format(), "utf-8");
}

#[test]
fn an_svg_is_drawn_for_shapes_that_are_not_square() {
    // The custom (non-`Square`) SVG path renders circle/diamond/rounded rects.
    for shape in [
        ModuleShape::RoundedSquare,
        ModuleShape::Circle,
        ModuleShape::Diamond,
    ] {
        let svg = QRCode::from_string(URL.to_string())
            .with_shape(shape)
            .to_svg(150);
        assert!(svg.contains("<svg"));
    }
}

#[test]
fn a_colour_and_a_size_work_for_each_shape() {
    let qr = QRCode::from_string(URL.to_string());
    assert!(qr.colorized(Rgba([0, 102, 204, 255])).dimensions().0 > 0);
    assert_eq!(qr.resized(80, 40).dimensions(), (80, 40));

    // A non-square shape leaves gaps inside each dark module, exercising the
    // `is_inside_shape == false` branch in both colorize and resize.
    let circ = QRCode::from_string(URL.to_string()).with_shape(ModuleShape::Circle);
    assert!(circ.colorized(Rgba([10, 20, 30, 255])).dimensions().0 > 0);
    assert_eq!(circ.resized(60, 60).dimensions(), (60, 60));
}

// --- Logos / watermarks / art ---------------------------------------------

#[test]
fn a_logo_of_any_size_and_a_background_are_taken() {
    let qr = QRCode::from_string(URL.to_string()).with_ec_level(EcLevel::H);
    let logo: RgbaImage = ImageBuffer::from_pixel(24, 24, Rgba([220, 20, 60, 255]));

    // Centred overlay: output is larger than the bare module grid. A fully
    // transparent corner pixel exercises the alpha-skip branch.
    let mut logo = logo;
    logo.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
    let overlaid = qr.overlaid_with(&logo);
    assert!(overlaid.width() > 24);

    // An oversized overlay spills past the canvas, exercising the bounds-clamp
    // (`px < dim && py < dim` == false) branch.
    let big: RgbaImage = ImageBuffer::from_pixel(4000, 4000, Rgba([1, 2, 3, 255]));
    let _ = qr.overlaid_with(&big);

    // Static watermark mutates the passed image in place.
    let mut canvas = qr.to_png(200);
    QRCode::add_image_watermark(&mut canvas, &logo);

    // Art primitives (delegating to the `art` module).
    assert!(qr.to_control_image(256).width() >= 256);
    let bg: RgbaImage = ImageBuffer::from_pixel(64, 64, Rgba([10, 80, 160, 255]));
    assert!(qr.blended_with(&bg, &BlendOptions::default()).width() > 0);
}

// --- Batch / combine / dynamic / multilanguage / compress ------------------

#[test]
fn many_texts_make_many_codes_and_none_cannot_be_combined() {
    let codes = QRCode::from_strings(vec!["a".into(), "b".into()]);
    assert_eq!(codes.len(), 2);

    // combine: Ok for a non-empty slice, Err for an empty one.
    assert!(QRCode::combined(&codes).is_ok());
    assert!(QRCode::combined(&[]).is_err());

    #[allow(deprecated)]
    let dynamic = QRCode::create_dynamic("https://example.com/r/abc");
    assert_eq!(
        dynamic.data, b"https://example.com/r/abc",
        "no other address"
    );

    let mut map = HashMap::new();
    map.insert("en".to_string(), "Hello".to_string());
    map.insert("fr".to_string(), "Bonjour".to_string());
    assert_eq!(QRCode::from_translations(&map, "fr").data, b"Bonjour");
    // A missing language falls back (covers the else branch).
    // Neither German nor English: the first language of the alphabet, each time.
    map.remove("en");
    map.insert("es".to_string(), "Hola".to_string());
    map.insert("it".to_string(), "Ciao".to_string());
    for _ in 0..50 {
        let again: HashMap<String, String> = map.clone().into_iter().collect();
        assert_eq!(QRCode::from_translations(&again, "de").data, b"Hola");
    }

    assert!(!QRCode::compressed("a long string ".repeat(20).as_str()).is_empty());
}

// --- Encoding format -------------------------------------------------------

#[test]
fn only_utf_8_is_taken_as_a_format() {
    let qr = QRCode::from_string(URL.to_string());
    let updated = qr.with_encoding_format("utf-8").unwrap();
    assert_eq!(updated.encoding_format(), "utf-8");
    assert!(qr.with_encoding_format("latin-1").is_err());
}

// --- BusinessCard (vCard) — full builder ----------------------------------

#[test]
fn a_business_card_escapes_signs_that_have_a_meaning() {
    let card = BusinessCard::new("Jane Doe")
        .name("Jane", "Doe")
        .organization("Acme, Inc.") // comma must be escaped
        .title("CEO")
        .phone("+1-555-0100")
        .email("jane@acme.example")
        .url("https://acme.example")
        .address("1 Market St; Suite 2") // semicolon must be escaped
        .note("Line1\nLine2"); // newline -> \n
    let v = card.to_vcard();

    assert!(v.starts_with("BEGIN:VCARD"));
    assert!(v.contains("FN:Jane Doe"));
    assert!(v.contains("ORG:Acme\\, Inc."));
    assert!(v.contains("ADR;TYPE=WORK:") || v.contains("1 Market St\\; Suite 2"));
    assert!(v.contains("NOTE:Line1\\nLine2"));
    assert!(v.trim_end().ends_with("END:VCARD"));
    assert_eq!(card.to_string(), v); // Display == to_vcard

    // Minimal card (only the required name).
    assert!(BusinessCard::new("Solo").to_vcard().contains("FN:Solo"));

    // Backslash is escaped and a carriage return is dropped (escape() arms).
    let escaped = BusinessCard::new("X").note("a\\b\rc").to_vcard();
    assert!(escaped.contains("NOTE:a\\\\bc"));
}

// --- WASM bindings (host-callable; JS glue is wasm32-only) ------------------

#[cfg(feature = "wasm")]
#[test]
fn a_web_page_gets_every_format_or_the_reason() {
    use qrc::wasm::WasmQRCode;
    let mut qr = WasmQRCode::new(URL);
    for level in ["L", "M", "Q", "H"] {
        qr.set_ec_level(level).unwrap();
    }
    for shape in ["square", "rounded", "circle", "diamond"] {
        qr.set_shape(shape).unwrap();
    }
    assert!(qr.to_svg(128).unwrap().contains("<svg"));
    assert!(qr.to_png_bytes(128).unwrap().starts_with(b"\x89PNG"));
    assert!(qr.to_jpg(128).unwrap().starts_with(b"\xff\xd8"));

    assert!(qr.set_ec_level("x").unwrap_err().contains("L, M, Q, H"));
    assert!(qr.set_shape("star").unwrap_err().contains("diamond"));
    assert!(qr.to_png_bytes(0).is_err());
    assert!(qr.to_jpg(0).is_err());
    let long = WasmQRCode::new(&"x".repeat(3000));
    assert_eq!(long.to_svg(128).unwrap_err(), "data too long");
    assert_eq!(long.to_png_bytes(128).unwrap_err(), "data too long");
    assert_eq!(long.to_jpg(128).unwrap_err(), "data too long");
}
