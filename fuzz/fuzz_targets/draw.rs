// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Drawing never stops the program, at any size and shape. Two bytes for
//! the size, one for the shape, one for the opacity of a watermark, the
//! rest is the data.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#![no_main]

use libfuzzer_sys::fuzz_target;
use qrc::{BlendOptions, ModuleShape, QRCode};

fuzz_target!(|input: &[u8]| {
    let Some(([wide, high, shape, opacity], data)) = input.split_first_chunk() else {
        return;
    };
    let shapes = [
        ModuleShape::Square,
        ModuleShape::RoundedSquare,
        ModuleShape::Circle,
        ModuleShape::Diamond,
    ];
    let code = QRCode::new(data.to_vec()).with_shape(shapes[usize::from(shape % 4)]);
    if code.try_to_qrcode().is_err() {
        return;
    }
    let (wide, high) = (u32::from(*wide), u32::from(*high));
    let mut picture = code.resized(wide, high);
    assert_eq!(picture.dimensions(), (wide, high));
    let mark = image::RgbaImage::from_pixel(high, wide, image::Rgba([9, 9, 9, *opacity]));
    QRCode::add_image_watermark(&mut picture, &mark);
    let _ = (
        code.to_svg(wide),
        code.to_terminal(),
        code.to_png_bytes(wide),
    );
    let options = BlendOptions {
        module_size: wide % 5,
        strength: f32::from(*opacity) / 100.0,
        dot_ratio: f32::from(*shape) / 100.0,
    };
    let _ = code.blended_with(&mark, &options);
});
