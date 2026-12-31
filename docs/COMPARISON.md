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
| `-M`, Micro QR | Not here |

The text never stands on the command line of `qrc`, because other programs can read it there. `printf` is a part of the shell and is not seen.

## From the crate qrcode

| qrcode | qrc |
| :--- | :--- |
| `QrCode::new(text)?` | `QRCode::from_string(text)`. A text that is too long shows itself at `try_to_qrcode()?` |
| `QrCode::with_error_correction_level(text, EcLevel::H)?` | `QRCode::from_string(text).with_ec_level(EcLevel::H)` |
| `.render::<svg::Color>().build()` | `.to_svg(512)` |
| `.render::<Luma<u8>>().build()` | `.to_image(512)`, or `.to_png_bytes(512)?` for a finished file |
| `.render::<unicode::Dense1x2>().build()` | `.to_terminal()` |
| `Version::Micro(n)` | Not here |

## From fast_qr or qrcodegen

Both also give you the modules to draw yourself. Here `try_to_qrcode()?` returns them, and the calls in the table above draw them for you.

## When to stay

- You need Micro QR: stay with qrcode or qrencode.
- You need the same encoder in C, Java or Python: qrcodegen exists in six languages.
- You must read codes: `qrc` only writes them.

The [table in the README](../README.md#ecosystem-comparison) compares what each project shows. No speed was measured.
