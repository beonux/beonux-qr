// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The macros work by their path alone: this file imports nothing of `qrc`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[test]
fn every_macro_works_without_an_import() {
    let code = qrc::qr_code!(b"a".to_vec());
    let strong = qrc::qr_code_with_ec!(b"a".to_vec(), qrc::EcLevel::H);
    assert_eq!(strong.ec_level, qrc::EcLevel::H);
    for format in ["png", "jpg", "gif"] {
        assert!(!qrc::qr_code_to!(b"a".to_vec(), format, 64)
            .unwrap()
            .is_empty());
    }
    let mut picture = qrc::resize!(code, 64);
    let mark = image::RgbaImage::new(4, 4);
    qrc::add_image_watermark!(&mut picture, &mark);
    assert!(qrc::overlay_image!(code, &mark).width() > 0);
    assert!(qrc::set_encoding_format!(code, "utf-8").is_ok());
    assert_eq!(qrc::batch_generate_qr!(vec!["a".to_string()]).len(), 1);
    assert!(!qrc::compress_data_macro!("a").is_empty());
    assert!(qrc::combine_qr_codes!([code]).is_ok());
    let spanish = qrc::create_multilanguage_qr! { "es"; "en" => "Hello", "es" => "Hola" };
    assert_eq!(spanish.data, b"Hola");
    let english = qrc::create_multilanguage_qr! { "en" => "Hello", "es" => "Hola" };
    assert_eq!(english.data, b"Hello");
}

#[allow(deprecated)] // it still has to work
#[test]
fn the_deprecated_macro_works_without_an_import() {
    assert_eq!(qrc::create_dynamic_qr!("a").data, b"a");
}
