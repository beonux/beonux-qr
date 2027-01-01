<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<p align="center">
  <img src="https://cloudcdn.pro/qrc/v1/logos/qrc.svg" alt="QRC logo" width="128" />
</p>

<h1 align="center">QRC</h1>

<p align="center">
  Text in, QR code out: PNG, JPEG, GIF, SVG, PDF, EPS or your terminal. A Rust library and a program, with no unsafe code.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-qr/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-qr/ci.yml?branch=main&style=for-the-badge&label=build&logo=github" alt="Build" /></a>
  <a href="https://crates.io/crates/qrc"><img src="https://img.shields.io/crates/v/qrc.svg?style=for-the-badge&color=fc8d62&logo=rust" alt="Registry" /></a>
  <a href="https://docs.rs/qrc"><img src="https://img.shields.io/badge/docs.rs-qrc-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" alt="Docs" /></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg?style=for-the-badge" alt="License: Apache-2.0 OR MIT" /></a>
  <a href="docs/POLICIES.md"><img src="https://img.shields.io/badge/MSRV-1.85-93450a.svg?style=for-the-badge&logo=rust" alt="MSRV 1.85" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-qr"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-qr?style=for-the-badge&label=scorecard" alt="OpenSSF Scorecard" /></a>
  <a href="https://www.bestpractices.dev/projects/19059"><img src="https://img.shields.io/cii/percentage/19059?style=for-the-badge&amp;label=OpenSSF%20Best%20Practices&amp;logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/qrc/v1/images/demo-0.0.9.gif" alt="A terminal: qrc draws a web address as a QR code, writes a heart-shaped code to an SVG file, and draws the code of a guest Wi-Fi network" width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install): Cargo, source, the program
- [Requirements](#requirements): toolchain floor, platforms
- [Quick Start](#quick-start): a code in four lines

**The QRC ecosystem**

- [The QRC ecosystem](#the-qrc-ecosystem): the repositories around this one

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): what is supported and what is not
- [Ecosystem comparison](#ecosystem-comparison): how the crate compares with its neighbours
- [Benchmarks](#benchmarks): measured numbers with the host stated
- [Features](#features): drawing, styling, payloads, macros
- [Configuration](#configuration): level, shape, limits
- [Examples](#examples): runnable example index

**Operational**

- [When not to use QRC](#when-not-to-use-qrc): limitations
- [Development](#development): make targets, fuzzing, proofs, CI
- [Security](#security): guarantees and what they rest on
- [Documentation](#documentation): all reference docs
- [Stability guarantees](#stability-guarantees): versions, output, minimum toolchain
- [License](#license)

---

## Install

### As a Rust library

The repository is `beonux-qr`; the crate and the program are called `qrc`.

```bash
cargo add qrc
```

### As a program

```bash
cargo install qrc
printf 'https://example.com' | qrc                     # on the terminal
printf 'https://example.com' | qrc --format svg > code.svg
```

The text comes only from standard input, because every program on a computer can read the command lines of the others, and a Wi-Fi code holds a password. `qrc --help` lists the options.

[`docs/PACKAGING.md`](docs/PACKAGING.md) has recipes for Arch Linux, Debian, Ubuntu, Fedora, Red Hat Enterprise Linux and Homebrew. No collection has the package yet.

### Build from source

```bash
git clone https://github.com/beonux/beonux-qr.git
cd beonux-qr
cargo build --release
```

### Cargo features

| Feature | Default | Enables |
| :--- | :---: | :--- |
| `wasm` | no | `qrc::wasm`: bindings for browsers through `wasm-bindgen`; `make wasm` builds the module, and `wasm-bindgen --target web` writes the JavaScript for it |

---

## Requirements

- **Rust 1.85 or newer,** the version of Debian Stable. `rust-version` in `Cargo.toml` is the floor, and a CI job builds on exactly 1.85.1 ([`docs/POLICIES.md`](docs/POLICIES.md)).
- **Linux, macOS or Windows.** CI runs the tests on all three.
- **The standard library.** The crate is not `no_std`.

---

## Quick Start

```rust
use qrc::QRCode;

let code = QRCode::from_string("https://example.com".to_string());

let svg: String = code.to_svg(512);
let png: Vec<u8> = code.to_png_bytes(512).expect("a PNG in memory");
println!("{}", code.to_terminal());

assert!(svg.starts_with("<svg") && png.starts_with(b"\x89PNG"));
```

Every picture has the light border of four modules that scanners need, inside the width you ask for.

---

## The QRC ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Codes | QR code model 2, versions 1 to 40, levels L, M, Q and H | Supported |
| Data | Digits, alphanumeric and bytes, mixed so that the code is as small as it can be | Supported |
| Data | UTF-8 marked as such (ECI 26) | Supported |
| Data | Kanji mode, and one text in up to 16 codes | Supported, when you ask for it |
| Data | FNC1, other character sets | Not supported |
| Codes | Micro QR, M2 to M4 | Supported, when you ask for it |
| Codes | Micro QR M1, rMQR | Not supported |
| Codes | A smallest version, a mask, the highest level that costs no room | Supported |
| Output | PNG, JPEG, GIF, SVG, terminal, single modules | Supported |
| Output | PDF and EPS in millimetres, as shapes and not as pixels | Supported |
| Style | Four module shapes, 24 palettes, free colours, a clear ground, six figures, a caption | Supported |
| Style | A logo that hides at most half of what the code can repair | Supported |
| Payloads | vCard, Wi-Fi, MeCard, EMVCo, SEPA, one-time passwords, GS1 Digital Link, events, messages | Supported |
| Reading | Finding codes in photographs | Not supported |

---

## Ecosystem comparison

What each project's own README shows, read on 2026-12-28. A dash means that the README does not mention it, not that it is impossible.

| Project | SVG | Raster pictures | Terminal | Module shapes | Micro QR | Payload builders |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`qrc`** | Yes | Yes | Yes | Yes | Yes | Yes |
| `qrcode` | Yes | Yes | Yes | - | Yes | - |
| `fast_qr` | Yes | Yes | Yes | Yes | - | - |
| `qrcodegen` | - | - | - | - | - | - |

`qrcodegen` gives the modules and leaves the drawing to you; it exists in six languages. [Benchmarks](#benchmarks) compares the speed. [Coming from another tool](docs/COMPARISON.md) puts the calls of qrencode and `qrcode` beside ours.

---

## Benchmarks

### Beside other crates

Median time to make the modules of one code at level M, in microseconds, on an Apple M1 Pro with macOS 27.3 and rustc 1.101.0, on 2027-01-01. The computer was in normal use. Each crate chooses version and mask by itself; nothing is drawn.

| Text | Bytes | `qrc` 0.0.10 | `fast_qr` 0.15.0 | `qrcodegen` 1.8.0 | `qrcode` 0.15.0 |
| :--- | ---: | ---: | ---: | ---: | ---: |
| A web address | 27 | 18.5 | 38.3 | 71.2 | 353 |
| The same in capitals | 27 | 14.2 | 31.2 | 41.8 | 252 |
| GS1 Digital Link | 56 | 22.5 | 46.6 | 98.0 | 476 |
| A payment (SPAYD) | 88 | 27.6 | 68.7 | 175 | 628 |
| Wi-Fi | 47 | 22.0 | 46.4 | 93.0 | 473 |
| Digits | 400 | 54.8 | 114 | 328 | 1,381 |
| A page of text | 1,200 | 318 | 680 | 2,338 | 9,408 |
| Japanese in UTF-8 | 108 | 37.7 | 81.8 | 235 | 965 |

[How it was measured](docs/COMPARISON.md#how-the-speed-was-measured), with the program to run it again.

### Each step

Median of 31 rounds of 8 ms each, single thread, on an Apple M1 Pro with macOS 27.3 and rustc 1.101.0, on 2027-01-01. The computer was in normal use, so read them as orders of magnitude.

| Scenario | Result |
| :--- | ---: |
| Encode 20 bytes | 22 µs |
| Encode 300 bytes | 107 µs |
| Encode 2,900 bytes | 923 µs |
| Encode 7,000 digits | 1.6 ms |
| Encode Kanji, 168 bytes | 49 µs |
| Encode a Micro QR code | 6.0 µs |
| Split 1,000 bytes into several codes | 1.5 ms |
| Draw SVG | 69 µs |
| Draw PNG, 512 pixels | 2.0 ms |
| Draw JPEG, 512 pixels | 4.3 ms |
| Draw GIF, 512 pixels | 4.7 ms |
| Draw on the terminal | 48 µs |
| Lay out a design, heart | 281 µs |
| Lay out the b of Beonux | 11.0 ms |
| Lay out a design with a logo | 104 µs |
| Write a design as PDF | 3.0 ms |
| Write a design as EPS | 244 µs |
| A SEPA transfer, text and code | 34 µs |

Run `make bench` for your own computer. The code is in [`benches/qrc.rs`](benches/qrc.rs).

---

## Features

### Pictures

```rust
use image::Rgba;
use qrc::{EcLevel, ModuleShape, QRCode};

let code = QRCode::from_string("https://example.com".to_string())
    .with_ec_level(EcLevel::H)
    .with_shape(ModuleShape::Circle);

let jpg: Vec<u8> = code.to_jpg(512).expect("a JPEG in memory");
let gif: Vec<u8> = code.to_gif(512).expect("a GIF in memory");
let blue: image::RgbaImage = code.colorized(Rgba([0, 51, 153, 255]));

assert!(jpg.starts_with(&[0xFF, 0xD8]) && gif.starts_with(b"GIF89a"));
assert_eq!(blue.width(), blue.height());
```

`to_png`, `to_image`, `resized`, `colorized`, `overlaid_with` and `blended_with` return an `RgbaImage` of the [`image`](https://crates.io/crates/image) crate. Add `image = "0.25"` to your own dependencies to name its types.

### Designs

A design has colours, a figure that the code becomes, and a line below it that says what a scan does.

```rust
use qrc::design::{Design, Outline, Palette};
use qrc::QRCode;

let design = Design {
    palette: Palette::named("macos-pink").expect("one of the names"),
    outline: Outline::Heart,
    caption: "Scan to play".to_string(),
    ..Design::default()
};
let picture = QRCode::from_string("https://example.com/play".to_string())
    .designed(&design)
    .expect("dark on light, and a short caption");

assert!(picture.to_svg(600).starts_with("<svg"));
assert!(picture.to_png_bytes(600).expect("a PNG in memory").starts_with(b"\x89PNG"));
```

| Part | Values |
| :--- | :--- |
| `Outline` | `None`, `Circle`, `Heart`, `Hexagon`, `Shield`, `Bubble`, `Beonux` |
| `Palette::named` | `black`, `beonux-dusk`, `beonux-porcelain`; `beonux-` with `blue`, `indigo`, `slate`, `rose`, `coral`, `gilt`, `green`, `graphite`; `macos-` with `blue`, `purple`, `pink`, `red`, `orange`, `yellow`, `green`, `mint`, `teal`, `cyan`, `indigo`, `brown`, `gray` |
| `Palette::of` | A colour of your own on white |
| `Eyes` | `Square`, or `Rounded` on the inside |
| `logo` | A PNG or a JPEG in the middle. The code grows until the logo hides at most half of what it can repair |
| `transparent` | No ground behind the code. Lay it on something light |
| `title` | What a screen reader says for the SVG. Without it, the caption or "QR code"; never the text of the code |

A picture for a printer is measured in millimetres and holds shapes, not pixels:

```rust
use qrc::design::Design;
use qrc::QRCode;

let label = QRCode::from_string("https://example.com".to_string())
    .designed(&Design::default())
    .expect("dark on light");

assert!(label.to_pdf(30.0).expect("1 to 5000 mm").starts_with(b"%PDF"));
assert!(label.to_eps(30.0).expect("1 to 5000 mm").starts_with(b"%!PS"));
```

A figure is the code: solid ink with the light modules flowing through it, and every line and curve measured by the golden ratio. Around the code the modules go on to the edge and mean nothing. The hole in the b of Beonux is empty because the code says so, not because modules were taken away. That leaves room for 21 characters, or 30 in a web address without a path, whose host is written in capitals, at the level L.

A figure trades some certainty for its looks. It has no light border of four modules, which the standard asks for, and its modules are smaller than in a code of the same size without a figure. The b in colours wants a clean, straight scan ([the measurements](docs/adr/0004-designs-around-the-code.md)). Take a design without a figure where every scan counts.

### Single modules

```rust
use qrc::{Color, EcLevel, QrCode};

let code = QrCode::new(b"https://example.com", EcLevel::M).expect("short enough");
let row: String = (0..code.width())
    .map(|x| if code[(x, 0)] == Color::Dark { '#' } else { '.' })
    .collect();

assert!(row.starts_with("#######."), "the edge of the first large square");
```

This is the code without its border. Leave four light modules around it when you draw it, or two around a Micro QR code.

`QrCode::with` takes wishes: a smallest version, a mask, the highest level that needs no more room, Kanji mode, or a Micro QR code. `QrCode::split` writes one text into up to 16 codes, which a scanner joins again.

```rust
use qrc::{EcLevel, QrCode, Wishes};

let small = Wishes { micro: true, ..Wishes::default() };
let part = QrCode::with(b"PART 7", EcLevel::L, &small).expect("a short text");
assert!(part.is_micro() && part.width() <= 17);

let codes = QrCode::split(&[b'a'; 500], EcLevel::M, 10).expect("at most 16");
assert!(codes.len() > 1);
```

ZXing reads both. The camera of an iPhone read the two parts but not the Micro QR code, from a screen and from paper: try yours first.

### Payloads

`qrc::payload` writes the texts that phones act on, with the special characters escaped, so that a scan offers to save a contact or to join a network.

```rust
use qrc::payload::wifi::{WifiNetwork, WifiSecurity};
use qrc::QRCode;

let network = WifiNetwork::new("Cafe; upstairs")
    .security(WifiSecurity::Wpa)
    .password("correct horse");
let text = network.to_qr_string();
let svg = QRCode::from_string(text.clone()).to_svg(512);

assert!(text.contains(r"S:Cafe\; upstairs;"), "the semicolon is escaped");
assert!(svg.starts_with("<svg"));
```

| Builder | Module | Writes |
| :--- | :--- | :--- |
| `BusinessCard` | `payload::vcard` | vCard 3.0 |
| `WifiNetwork` | `payload::wifi` | `WIFI:` text to join a network |
| `MeCard` | `payload::mecard` | A short contact |
| `MerchantPayment` | `payload::emvco` | EMVCo merchant payment with its check sum, or an error that names the field |
| `SepaPayment` | `payload::sepa` | A transfer in euro that European banking apps fill in (EPC069-12, GiroCode), with the check digits of the account looked at |
| `OneTimePassword` | `payload::otp` | An `otpauth://` address for an authenticator app |
| `ProductLink` | `payload::link` | GS1 Digital Link: product number, batch, serial number and last day in one web address |
| `Event` | `payload::event` | An event for the calendar |
| `email`, `sms`, `call`, `place` | `payload::message` | A letter, a text message, a call, a place on the map |

### Macros

`qr_code!`, `qr_code_with_ec!`, `qr_code_to!`, `add_image_watermark!`, `resize!`, `set_encoding_format!`, `overlay_image!`, `batch_generate_qr!`, `compress_data_macro!`, `combine_qr_codes!`, `create_multilanguage_qr!` and the deprecated `create_dynamic_qr!`. Each calls the method of the same purpose; [`examples/macros.rs`](examples/macros.rs) shows them.

---

## Configuration

| Setting | Values | Default |
| :--- | :--- | :--- |
| `with_ec_level` | `EcLevel::L`, `M`, `Q`, `H`: about 7, 15, 25 or 30 percent of the code may be damaged | `M` |
| `with_shape` | `ModuleShape::Square`, `RoundedSquare`, `Circle`, `Diamond` | `Square` |

The largest code holds this much:

| Level | Digits | Alphanumeric | Bytes |
| :--- | ---: | ---: | ---: |
| L | 7,089 | 4,296 | 2,953 |
| M | 5,596 | 3,391 | 2,331 |
| Q | 3,993 | 2,420 | 1,663 |
| H | 3,057 | 1,852 | 1,273 |

`QRCode::try_to_qrcode` and `QrCode::new` return `QrError::DataTooLong` for more. The functions that draw panic, so check first when the data comes from outside:

```rust
use qrc::{QRCode, QrError};

let code = QRCode::from_string("x".repeat(3_000));
assert_eq!(code.try_to_qrcode(), Err(QrError::DataTooLong));
```

---

## Examples

`cargo run --example basic` runs one of them. `business_card`, `art_qr` and `control_image` leave a picture in the folder that you start them in; the others keep to the temporary folder.

| Example | Shows |
| :--- | :--- |
| `basic` | Codes from bytes, strings and vectors |
| `kinds` | Every version, level and mask, Micro QR, Kanji, one text in several codes |
| `formats` | PNG, JPEG, GIF and SVG |
| `print_files` | PDF, EPS and a PNG, as wide as you say in millimetres |
| `colorize` | A colour of your own |
| `resize` | Sizes for print, web and icons |
| `watermark`, `overlay` | A picture in the corner, a logo in the centre |
| `batch`, `combine` | Many codes; several in one picture |
| `compress`, `encoding` | Compressed data; the encoding setting |
| `gallery` | Every figure and every palette |
| `logo` | A logo that is counted against the error correction |
| `browser` | What a web page calls; needs `--features wasm` |
| `camera_sheet` | A page with 27 codes to try a phone on |
| `campaign` | Posters with a caption: an app, a try-on, a playlist, a discount |
| `product_label` | A code for the till and the shopper, with batch and last day |
| `scavenger_hunt` | One code for each prize |
| `guest_wifi` | A sign for a table |
| `messages` | Letters, text messages, calls, places and events |
| `dynamic` | A printed code whose destination can change |
| `multilingual` | One text of several languages |
| `macros` | All macros |
| `vcard`, `wifi`, `mecard`, `emvco` | One payload each |
| `transfer` | A transfer in euro, with a mistyped account refused |
| `one_time_password` | An account for an authenticator app |
| `business_card` | A contact with a logo |
| `control_image`, `art_qr` | A code mixed into a picture |

---

## When not to use QRC

- **To read codes.** The crate only makes them.
- **For rMQR, FNC1 or Micro QR M1.** They are not here.
- **Without the standard library.** [`qrcodegen`](https://crates.io/crates/qrcodegen) returns plain modules and draws nothing.
- **For art that must scan.** `blended_with` mixes a code into a picture; whether phones still read it depends on the picture. Test each one.

---

## Development

```bash
make check      # format, clippy, tests, docs, licences, complexity, dependencies
make coverage   # every line, function and region is reached by a test
make proofs     # the Lean proofs
make anneal     # the Anneal proof about the Rust code
make fuzz       # the five fuzz targets, one minute each (nightly)
make examples   # every example is started; every public function has one
make readers    # codes of every kind, read by a reader that is not ours
make bench      # how long each step takes and the most memory, with limits
make wasm       # the module for browsers
make markdown   # the form of every page, by markdownlint (npm)
make licences   # every file names its licence
```

All of them but `make fuzz` run in CI for every pull request. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

---

## Security

- **No `unsafe` code.** `#![forbid(unsafe_code)]` holds for the whole crate.
- **Two direct dependencies**: `image`, with only four of its formats, and `miniz_oxide`. A count of all packages in the lock file is kept, and CI fails when it grows.
- **Read back.** Tests read codes of every version and level with a reader of their own, and a fuzz target does the same with random data. `make readers` draws 252 codes, damages each in five ways and reads them with [`rqrr`](https://crates.io/crates/rqrr), which somebody else wrote.
- **Proved in [Lean](https://lean-lang.org).** For all data: every block of a code, Micro QR included, divides evenly by the generator of its error correction, the length the library counts on is that of the cheapest split into modes, each mask begins again after twelve modules, and three wrong bits never turn one format or version into another. Tests compare the tables in the proofs with those of the library. [Anneal](https://github.com/google/anneal) proves one function as the compiler sees it: `step`, the arithmetic behind every check bit, is right for every polynomial and never panics. The drawing, the choice of the mask and the order of the blocks are tested, not proved. [`proofs/`](proofs/) holds the proofs.

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [API reference](https://docs.rs/qrc)
- [User manual](docs/USER-MANUAL.md): the program `qrc`, step by step. Also [in the Beonux handbook](https://docs.beonux.com/manuals/qr/) from release 0.0.1 of Beonux on
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): the way of a text through the library, and the decisions behind it
- [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md): what is stopped, and what is left to you
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [Codes in front of a phone](docs/CAMERAS.md): what a camera makes of each kind
- [Coming from another tool](docs/COMPARISON.md): the same calls, side by side
- [Decisions](docs/adr/README.md): what was decided, and why
- [`docs/PACKAGING.md`](docs/PACKAGING.md): for people who package the program
- [`docs/IMPLEMENTATION-PLAN.md`](docs/IMPLEMENTATION-PLAN.md): what is done and what is left
- [`docs/POLICIES.md`](docs/POLICIES.md): versions, minimum toolchain, dependencies
- [`CHANGELOG.md`](CHANGELOG.md): what changed in each release
- [`CONTRIBUTING.md`](CONTRIBUTING.md): how to change something here

---

## Stability guarantees

- **Versions** go up in steps of 0.0.1. Before 1.0 any release may change the API; the changelog says so.
- **The modules of a code** may change between releases when a better choice is found. Every one stays a valid code for the same data.
- **The minimum toolchain** rises only in a release that names it in the changelog.

---

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT licence](LICENSE-MIT), at your option. Unless you say otherwise, what you contribute is licensed the same way, without further terms.

QR Code is a registered trademark of DENSO WAVE INCORPORATED.
