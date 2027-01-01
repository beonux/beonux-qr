// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Whatever is encoded must be read back the same. The first byte is the
//! level and the wishes, the rest the data.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use libfuzzer_sys::fuzz_target;
use qrc::{EcLevel, QrCode, Wishes};

fuzz_target!(|input: &[u8]| {
    let Some((first, data)) = input.split_first() else {
        return;
    };
    let level = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H][usize::from(first % 4)];
    if let Ok(code) = QrCode::new(data, level) {
        let marked = !data.is_ascii() && std::str::from_utf8(data).is_ok();
        assert_eq!(qrc::read(&code), (data.to_vec(), marked));
    }
    let mut wishes = Wishes {
        kanji: first & 4 != 0,
        strongest: first & 8 != 0,
        least_version: first >> 4,
        ..Wishes::default()
    };
    if let Ok(code) = QrCode::with(data, level, &wishes) {
        assert!(code.version() >= wishes.least_version && code.level() >= level);
        assert_eq!(qrc::read(&code).0, data);
    }
    if let Ok(codes) = QrCode::split(data, level, wishes.least_version) {
        let parts: Vec<Vec<u8>> = codes.iter().map(|code| qrc::read(code).0).collect();
        assert!(codes.len() <= 16 && parts.concat() == data);
    }
    (wishes.micro, wishes.least_version) = (true, first >> 5);
    if let Ok(code) = QrCode::with(data, level, &wishes) {
        assert!(data.len() <= 35 && code.is_micro() && code.level() >= level);
    }
});
