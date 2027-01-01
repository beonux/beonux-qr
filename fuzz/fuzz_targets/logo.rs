// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Any file may be given as a logo: it is refused, or every format holds it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use libfuzzer_sys::fuzz_target;
use qrc::design::{Design, Logo};
use qrc::QRCode;

fuzz_target!(|file: &[u8]| {
    let Ok(logo) = Logo::new(file) else {
        return;
    };
    let design = Design {
        logo: Some(logo),
        ..Design::default()
    };
    let code = QRCode::from_string("https://example.com".to_string());
    let picture = code.designed(&design).expect("a short text has room");
    assert!(picture.to_svg(90).contains("<image "));
    assert!(picture.to_pdf(20.0).is_ok() && picture.to_eps(20.0).is_ok());
    assert_eq!(picture.to_image(90).width(), 90);
});
