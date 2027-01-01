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

The [table in the README](../README.md#ecosystem-comparison) compares what each project shows. No speed was measured.
