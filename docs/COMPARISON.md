<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# qrc · coming from another tool

The codes are the same everywhere: any scanner reads them. Only the way to ask for one changes.

## From qrencode, in a terminal

| qrencode | qrc |
| :--- | :--- |
| `qrencode -t ANSIUTF8 'TEXT'` | `printf 'TEXT' \| qrc` |
| `qrencode -t SVG -o code.svg 'TEXT'` | `printf 'TEXT' \| qrc --format svg > code.svg` |
| `qrencode -o code.png 'TEXT'` | `printf 'TEXT' \| qrc --format png > code.png` |
| `-s 8`, the size of one square | `--size 512`, the size of the whole picture |
| `-l H` | `--level H`. Without it qrencode takes L and qrc takes M |
| `-r FILE` | `qrc < FILE` |
| `-m 4`, the border | Always four squares, as the standard asks |
| `-M`, Micro QR | `--micro` |
| `-v 5`, the version | `--least-version 5` |
| `-k`, Kanji mode | `--kanji` |
| `-S`, several codes for one text | `QrCode::split` in the library |
| `-t EPS -s 8`, for a printer | `--format eps --width 50`, in millimetres; also `pdf` |
| `--foreground=1d1d1f --background=ffffff00` | `--ink '#1d1d1f' --paper none` |

The text never stands on the command line of `qrc`, because other programs can read it there. `printf` is a part of the shell and is not seen.

## From `dms qr`, in the shell of Beonux

Every option of `dms qr` that changes a code has its answer. Read on 2027-01-01 in `core/cmd/dms/commands_qr.go`.

| `dms qr` | qrc |
| :--- | :--- |
| `--ecc L\|M\|Q\|H` | `--level L\|M\|Q\|H` |
| `--qr-version 10` | `--least-version 10`. A longer text gets a larger code in place of an error |
| `--module-size 12` | `--size PIXELS`, the whole picture |
| `--fg '#1d1d1f'`, `--bg '#ffffff'` | `--ink '#1d1d1f'`, `--paper '#ffffff'`. Too little contrast is an error |
| `--transparent` | `--paper none` |
| `--shape square\|circle` | `--shape square\|circle`, and also `rounded` and `diamond` |
| `--logo FILE`, which takes level H | `--logo FILE`, which takes the level and the size that the logo needs, by count |
| `--logo-scale N` | Not here: the picture is as large as the code can bear, about a fifth |
| `--border`, `--quiet-zone 2` | Not here: the border is always four squares, as ISO/IEC 18004 asks |
| `--invert` | Not here: many readers want dark on light. In a terminal `qrc` sets black and white itself |
| `--render`, `--no-render` | `--format terminal`, or any other format |
| `--output FILE`, `--stdout` | Standard output |
| `--clipboard`, `--copy-text`, `dms qr wifi` | They stay with the shell, which has the clipboard and the saved network |

## From the crate qrcode

| qrcode | qrc |
| :--- | :--- |
| `QrCode::new(text)?` | `QRCode::from_string(text)`. A text that is too long shows itself at `try_to_qrcode()?` |
| `QrCode::with_error_correction_level(text, EcLevel::H)?` | `QRCode::from_string(text).with_ec_level(EcLevel::H)` |
| `.render::<svg::Color>().build()` | `.to_svg(512)` |
| `.render::<Luma<u8>>().build()` | `.to_image(512)`, or `.to_png_bytes(512)?` for a finished file |
| `.render::<unicode::Dense1x2>().build()` | `.to_terminal()` |
| `QrCode::with_version(text, Version::Normal(5), level)?` | `QrCode::with(text, level, &Wishes { least_version: 5, ..Wishes::default() })?` |
| `Version::Micro(n)` | `Wishes { micro: true, .. }` |

## From fast_qr or qrcodegen

Both also give you the modules to draw yourself. Here `try_to_qrcode()?` returns them, and the calls in the table above draw them for you.

## When to stay

- You need the smallest Micro QR code, M1: qrencode makes it. It can only tell that it is damaged, so `qrc` leaves it out.
- You need the same encoder in C, Java or Python: qrcodegen exists in six languages.
- You must read codes: `qrc` only writes them.

The [table in the README](../README.md#ecosystem-comparison) compares what each project shows, and [Benchmarks](../README.md#benchmarks) how fast each is.

## How the speed was measured

Each crate makes the modules of the same text at level M, again and again for 0.4 seconds, and the median counts. The crates to compare with are no part of this repository, so the program stands here. Put it beside a clone of `beonux-qr` and call `cargo run --release`.

`Cargo.toml`:

```toml
[package]
name = "compare"
version = "0.0.0"
edition = "2021"

[dependencies]
qrc = { path = "../beonux-qr" }
fast_qr = { version = "=0.15.0", default-features = false }
qrcode = { version = "=0.15.0", default-features = false }
qrcodegen = "=1.8.0"
```

`src/main.rs`:

```rust
use std::{hint::black_box, time::Instant};

fn median<T>(mut work: impl FnMut() -> T) -> f64 {
    let (mut times, begin) = (Vec::new(), Instant::now());
    while begin.elapsed().as_millis() < 400 || times.len() < 15 {
        let start = Instant::now();
        black_box(work());
        times.push(start.elapsed().as_secs_f64() * 1e6);
    }
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let texts = [
        "https://beonux.com/download".to_string(),
        "HTTPS://BEONUX.COM/DOWNLOAD".to_string(),
        "https://id.gs1.org/01/09506000134352/10/ABC123?17=271231".to_string(),
        "SPD*1.0*ACC:CZ5855000000001265098001*AM:480.50*CC:CZK*X-VS:1234567890*MSG:Order 7k2m9x4q".to_string(),
        "WIFI:T:WPA;S:Cafe Beonux;P:correct-horse-9281;;".to_string(),
        "1234567890".repeat(40),
        "Beonux, a b. ".repeat(93)[..1200].to_string(),
        "東京都渋谷区".repeat(6),
    ];
    println!("qrc fast_qr qrcodegen qrcode, in microseconds");
    for text in &texts {
        let ours = median(|| qrc::QrCode::new(text.as_bytes(), qrc::EcLevel::M).unwrap());
        let fast = median(|| fast_qr::QRBuilder::new(text.as_str()).ecl(fast_qr::ECL::M).build().unwrap());
        let nayuki = median(|| {
            use qrcodegen::{QrCode, QrCodeEcc, QrSegment, Version};
            let parts = QrSegment::make_segments(text);
            let (low, high) = (Version::new(1), Version::new(40));
            QrCode::encode_segments_advanced(&parts, QrCodeEcc::Medium, low, high, None, false).unwrap()
        });
        let level = qrcode::EcLevel::M;
        let other = median(|| qrcode::QrCode::with_error_correction_level(text, level).unwrap());
        println!("{ours:.1} {fast:.1} {nayuki:.1} {other:.1}");
    }
}
```
