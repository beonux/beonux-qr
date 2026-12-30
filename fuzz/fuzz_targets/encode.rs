// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Whatever is encoded must be read back the same. The first byte is the
//! level, the rest the data.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#![no_main]

use libfuzzer_sys::fuzz_target;
use qrc::{EcLevel, QrCode};

fuzz_target!(|input: &[u8]| {
    let Some((level, data)) = input.split_first() else {
        return;
    };
    let level = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H][usize::from(level % 4)];
    if let Ok(code) = QrCode::new(data, level) {
        let marked = !data.is_ascii() && std::str::from_utf8(data).is_ok();
        assert_eq!(qrc::read(&code), (data.to_vec(), marked));
    }
});
