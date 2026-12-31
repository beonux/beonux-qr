// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Writes the sums in reference.txt. Nothing builds this file here, so that
//! the crate does not depend on a second encoder: put it into a crate of its
//! own with `qrcodegen = "=1.8.0"`, run it, and compare.

use qrcodegen::{Mask, QrCode, QrCodeEcc::*, QrSegment, Version};
fn main() {
    for (name, level) in [("L", Low), ("M", Medium), ("Q", Quartile), ("H", High)] {
        level_of(name, level);
    }
}

fn sum_of(code: &QrCode) -> u32 {
    let side = 0..code.size();
    let modules = side.clone().flat_map(|y| side.clone().map(move |x| (x, y)));
    modules.fold(0x811c_9dc5, |sum, (x, y)| {
        (sum ^ u32::from(code.get_module(x, y))).wrapping_mul(0x0100_0193)
    })
}

fn level_of(name: &str, level: qrcodegen::QrCodeEcc) {
        let mut length = 0;
        for v in 1..=40 {
            let version = Version::new(v);
            let make = |length: usize, mask| {
                let data: Vec<u8> = (0..length).map(|i| b'a' + (i % 26) as u8).collect();
                QrCode::encode_segments_advanced(&[QrSegment::make_bytes(&data)], level, version, version, mask, false).ok()
            };
            while make(length + 1, Some(Mask::new(0))).is_some() { length += 1; }
            print!("{v} {name} {length}");
            for mask in 0..8 {
                let code = make(length, Some(Mask::new(mask))).unwrap();
                print!(" {:08x}", sum_of(&code));
            }
            println!();
        }
}
