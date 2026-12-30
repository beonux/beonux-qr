// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! How long each step takes: `cargo bench`, or `cargo bench -- svg` for the
//! lines that hold a word. Without a benchmark crate: the median of many
//! short rounds is enough to compare two versions on one machine.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{ImageBuffer, Rgba};
use qrc::{BlendOptions, EcLevel, ModuleShape, QRCode, QrCode};
use std::hint::black_box;
use std::time::{Duration, Instant};

const ROUNDS: usize = 31;
const ROUND: Duration = Duration::from_millis(8);

/// Runs `work` for about a quarter of a second and prints the median time.
fn time<T>(name: &str, mut work: impl FnMut() -> T) {
    let wanted = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    if wanted.is_some_and(|w| !name.contains(&w)) {
        return;
    }
    let mut rounds: Vec<f64> = (0..ROUNDS)
        .map(|_| {
            let start = Instant::now();
            let mut runs = 0u32;
            while start.elapsed() < ROUND {
                black_box(work());
                runs += 1;
            }
            start.elapsed().as_secs_f64() * 1e6 / f64::from(runs)
        })
        .collect();
    rounds.sort_by(f64::total_cmp);
    let (low, high) = (rounds[ROUNDS / 10], rounds[ROUNDS - 1 - ROUNDS / 10]);
    println!(
        "{name:<28} {:>10.1} us   ({low:.1} to {high:.1})",
        rounds[ROUNDS / 2]
    );
}

fn encoding() {
    for (name, length) in [
        ("encode 20 bytes", 20),
        ("encode 300", 300),
        ("encode 2900", 2900),
    ] {
        let data = vec![b'a'; length];
        time(name, || QrCode::new(black_box(&data), EcLevel::L));
    }
    let digits = vec![b'7'; 7000];
    time("encode 7000 digits", || {
        QrCode::new(black_box(&digits), EcLevel::L)
    });
}

/// The reader is only built for tests and fuzzing: `make bench` asks for it.
#[cfg(fuzzing)]
fn reading() {
    for (name, length) in [("read 20 bytes", 20), ("read 2900", 2900)] {
        let code = QrCode::new(&vec![b'a'; length], EcLevel::L).unwrap();
        time(name, || qrc::read(black_box(&code)));
    }
}

fn drawing(qr: &QRCode) {
    let circles = qr.clone().with_shape(ModuleShape::Circle);
    time("svg squares", || qr.to_svg(512));
    time("svg circles", || circles.to_svg(512));
    time("picture 512", || qr.to_image(512));
    time("picture 512 circles", || circles.to_image(512));
    time("png 512", || qr.to_png_bytes(512));
    time("jpg 512", || qr.to_jpg(512));
    time("gif 512", || qr.to_gif(512));
    time("terminal", || qr.to_terminal());
    time("colorize", || qr.colorized(Rgba([200, 0, 0, 255])));
}

fn composing(qr: &QRCode) {
    let logo = ImageBuffer::from_pixel(60, 60, Rgba([200, 0, 0, 255]));
    time("overlay a logo", || qr.overlaid_with(&logo));
    time("control image 768", || qr.to_control_image(768));
    time("blend", || qr.blended_with(&logo, &BlendOptions::default()));
}

fn main() {
    let text = "https://qrclib.com/a/page?with=words";
    let qr = QRCode::from_string(text.to_string()).with_ec_level(EcLevel::H);
    encoding();
    #[cfg(fuzzing)]
    reading();
    drawing(&qr);
    composing(&qr);
}
