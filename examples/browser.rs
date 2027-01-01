// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a web page calls through the WebAssembly module, here without one.
//! `make wasm` builds the module.
//!
//! Run: `cargo run --example browser --features wasm`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::wasm::WasmQRCode;

fn main() -> Result<(), String> {
    let mut code = WasmQRCode::new("https://example.com");
    code.set_ec_level("Q")?;
    code.set_shape("circle")?;
    println!("SVG: {} letters", code.to_svg(512)?.len());
    println!("PNG: {} bytes", code.to_png_bytes(512)?.len());
    println!("JPEG: {} bytes", code.to_jpg(512)?.len());
    println!(
        "A level that is none: {}",
        code.set_ec_level("X").unwrap_err()
    );
    Ok(())
}
