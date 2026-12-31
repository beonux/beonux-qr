// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Programs written for 0.0.8 still build and get the same pictures.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![allow(deprecated)]

use image::{Rgba, RgbaImage};
use qrc::{BlendOptions, QRCode};
use std::collections::HashMap;

fn hello() -> QRCode {
    QRCode::from_string("hello".to_string())
}

#[test]
fn old_picture_names_draw_the_same_pictures() {
    let (code, logo) = (hello(), RgbaImage::from_pixel(9, 9, Rgba([200, 0, 0, 255])));
    let blue = Rgba([0, 0, 200, 255]);
    let options = BlendOptions::default();
    assert_eq!(code.colorize(blue), code.colorized(blue));
    assert_eq!(code.resize(80, 60), code.resized(80, 60));
    assert_eq!(code.overlay_image(&logo), code.overlaid_with(&logo));
    assert_eq!(
        code.blend_image(&logo, &options),
        code.blended_with(&logo, &options)
    );
    let two = [hello(), hello()];
    assert_eq!(QRCode::combine_qr_codes(&two), QRCode::combined(&two));
}

#[test]
fn old_text_names_give_the_same_codes() {
    let words = HashMap::from([("fr".to_string(), "Bonjour".to_string())]);
    assert_eq!(QRCode::create_multilanguage(&words, "fr").data, b"Bonjour");
    let codes = QRCode::batch_generate_qr_codes(vec!["a".into(), "b".into()]);
    assert_eq!(
        (codes.len(), codes[1].data.as_slice()),
        (2, b"b".as_slice())
    );
    assert_eq!(QRCode::compress_data("aaaa"), QRCode::compressed("aaaa"));
    assert_eq!(hello().get_encoding_format(), "utf-8");
    assert!(hello().set_encoding_format("utf-8").is_ok());
    assert!(hello().set_encoding_format("latin-1").is_err());
}
