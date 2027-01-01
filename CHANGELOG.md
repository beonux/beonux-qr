<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Changelog

All notable changes to **QRC** are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
While the crate is pre-1.0, minor breaking changes may land in patch releases.

## [0.0.10] - 2027-01-01

### Highlights

- **A logo that cannot break the code**: what it hides is counted, and the code grows until it can bear it.
- **Ready for a printer**: PDF and EPS in millimetres, made of shapes and not of pixels.
- **Fast**: a code takes half the time of `fast_qr`, or less, for the eight texts we measured.

### Changed

- **Breaking: `Design` has three more fields**, `logo`, `transparent` and `title`. Write `..Design::default()` at the end of a design, and
  it goes on to compile.
- **Breaking: `DesignError` and `QrError` have more cases**, and `DesignError` may gain others. Give a `match` an arm for the rest.
- **Breaking: `QRCode` has the field `wishes`.** Nothing changes for code that uses `QRCode::new` or `from_string`.
- **The b of Beonux is drawn anew**, with outer corners on its eyes, bolder strokes and a smaller hole. An iPhone did not read the old
  one, and read the new one 3 of 3 times from a screen. It now holds 21 characters instead of 18, or 30 in a web address without a path.
- **All figures have wider lines, and eyes with outer corners.** Strict scanners look for these corners: `rqrr` read none of the figures
  before, and now reads all of them.
- The eight masks are scored 64 modules at a time. Every code stays the same, and 1,200 bytes take 0.3 ms instead of 1.4 ms on an
  Apple M1 Pro.

### Added

- **Logos.** `Design::logo` takes a PNG or a JPEG. It hides at most half of what each block of the code can repair. Only its pixels are
  kept: the place where a photograph was taken stays out.
- **PDF and EPS**: `Artwork::to_pdf` and `to_eps`, with a width in millimetres.
- **Wishes.** `QrCode::with` and `QRCode::with_wishes` ask for a smallest version, a mask, the highest level that costs no room, Kanji
  mode or a Micro QR code (M2 to M4).
- **One text in several codes**: `QrCode::split`, up to 16.
- **SEPA payments** (`SepaPayment`, EPC069-12, also known as GiroCode), with the check digits of the account looked at, and **one-time
  passwords** (`OneTimePassword`) for an authenticator app.
- **Names for screen readers.** Each SVG has a role and a title: the caption, your own words, or "QR code". It never holds the text of the
  code.
- `Design::transparent` leaves the ground clear.
- `qrc` has `--logo`, `--ink`, `--paper`, `--format pdf` and `eps`, `--width`, `--title`, `--least-version`, `--strongest`, `--kanji`,
  `--micro`, and `--print`, which writes the completions and the manual page.
- Completions for PowerShell, and recipes for Homebrew and Red Hat Enterprise Linux. The archives of a release hold the manual page and the
  completions.
- `make readers` draws 252 codes, damages them and reads them with a reader that somebody else wrote. CI fails when it reads fewer than
  before.
- `docs/CAMERAS.md` and the example `camera_sheet`: a page with 27 codes to try a phone on, and what an iPhone
  made of each, from a screen and from paper.
- Six more examples, `kinds`, `print_files`, `logo`, `transfer`, `one_time_password` and `browser`. `make examples` starts all 33 in CI, and
  fails when a public function has none. `make bench` times every function that draws or encodes.
- Lean proves three more things: the check words of the smallest Micro QR codes, the distance between the formats of Micro QR codes, and
  that every mask begins again after twelve modules.
- `make markdown` checks the form of every page with markdownlint.

### Fixed

- **A release could start from a commit that is not on `main`**, or with checks that had not passed. It is refused now.
- **`make install` failed on macOS**, whose `install` cannot make folders on the way.
- `SECURITY.md` said that the program opens no file. It opens the one behind `--logo`.

## [0.0.9] - 2027-01-01

### Highlights

- **An encoder of its own**: each step from text to code is tested, fuzzed and, as a model, proved.
- **A small program**: `qrc` writes a code as PNG, SVG or on the terminal, and reads the text where no other program can see it.
- **Fewer packages**: two direct ones are left.

### Security

- **A payment field can no longer reach into the next one.** Up to 0.0.8 a merchant name of 100 characters or more could
  set the amount of a payment code. `to_emvco` now returns an `EmvcoError` for a value that its field cannot hold.

### Added

- **Designs.** `QRCode::designed` draws a code in one of 24 palettes (the themes and accents of Beonux, the system colours of
  macOS), in a figure (circle, heart, hexagon, shield, speech bubble, the b of Beonux) and with a caption such as "Scan to play".
  Colours that a scanner cannot tell apart are refused. `qrc` has `--outline`, `--palette`, `--eyes` and `--caption`.
- **A figure is the code itself**: solid ink, with the light modules flowing through it as lines. The hole of the b is empty: the
  bits that a scanner skips are chosen so that every module there is light, and the error correction stays whole. The eyes of a
  figure are round and it has no light border, so a strict scanner may not read it.
- **More kinds of code.** GS1 Digital Link for products (`ProductLink`, with a check of the product number), events for the
  calendar, letters, text messages, calls and places.
- Six more examples: `gallery`, `campaign`, `product_label`, `scavenger_hunt`, `guest_wifi`, `messages`.
- `make api` compares the interface with the last release in CI, and fails when a break has no entry here.
- `make demo` records the demo of the README from a recipe.
- Every version and level is compared with the codes of another encoder, qrcodegen, in the tests.
- `make bench` has a limit for each step and for the memory of the widest picture, and fails above it.
- A third fuzz target reads payments back.
- `qrc` takes `-h`, `--help` in any place, and `--name=value`.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another tool, qrencode and the crate `qrcode` among them.
- CI checks the form of every page.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Debian, Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- **The program `qrc`** (`cargo install qrc`): text from standard input,
  code to standard output as SVG, PNG or on the terminal. The text never
  stands in the command line, where other programs could read it.
- **`make install`** with a manual page, recipes for Arch and Debian, a
  threat model, and a list of parts with each release.
- **`QRCode::to_terminal`** draws the code with half blocks.

### Fixed

- **`qrc` wrote pictures too small to scan.** A PNG with fewer than two pixels for each module is now an error that names
  the size it needs.
- **`qrc` crashed on an argument that is not UTF-8.**
- **A contact without `name()` had no `N` property**, which vCard 3.0 requires. The address of a website is no longer
  escaped, which changed addresses with a comma or a semicolon.
- **The macros needed `QRCode` to be imported.** They work by their path alone now.
- **`from_translations` picked a random language** when neither the wanted one nor English was there. It takes the first in
  alphabetical order.
- **The browser module stopped for good on a text that is too long**, and took an unknown level or shape without a word.
  Its functions throw the reason now.
- **Pictures could often not be scanned.** `to_png`, `to_image`, `to_jpg`,
  `to_gif`, `resize` and `to_svg` with a shape drew the code without the
  quiet zone of four light modules that scanners need. All of them now have
  it, inside the width asked for.
- **Circles and diamonds could mostly not be scanned.** The three finder
  patterns are now solid in every shape.
- **Letters with accents came out wrong in some scanners.** Text outside
  ASCII is now marked as UTF-8 in the code (ECI 26).
- **`create_dynamic` pointed to a stranger's address.** It put the data
  behind the placeholder `https://your-api-endpoint.com/`, so scanning such
  a code sent the data there. It now encodes just the data, and is
  deprecated together with `create_dynamic_qr!`.
- **`add_image_watermark` stopped the program** when the watermark was
  larger than the picture. It is now cut off.

### Changed

- **Breaking: `MerchantPayment::to_emvco` returns a `Result`**, and `MerchantPayment` has no `Display` any more: a text that could be
  wrong must not be written without a word.
- **The oldest Rust is now 1.85** (was 1.89), the version of Debian Stable.
  The crate `image` goes back from 0.25.10 to 0.25.9 for it.
- **Functions are named by what they return.** The old names still work and
  say the new one when a program is built: `encoding_format` (was
  `get_encoding_format`), `with_encoding_format` (`set_encoding_format`),
  `from_translations` (`create_multilanguage`), `from_strings`
  (`batch_generate_qr_codes`), `compressed` (`compress_data`), `combined`
  (`combine_qr_codes`), `colorized` (`colorize`), `resized` (`resize`),
  `overlaid_with` (`overlay_image`) and `blended_with` (`blend_image`). The
  macros keep their names.
- **Breaking: the features `js-sys` and `wasm-bindgen` are gone.** Cargo had made them from optional packages. `wasm` is the one to use.
- **Breaking: QR codes are encoded by this crate itself.** The `qrcode`
  crate is gone. `QrCode`, `Color`, `EcLevel` and `QrError` are now types of
  `qrc`; `QrCode::version` returns a number, and the only `QrError` is
  `DataTooLong`.
- **Breaking: `combined` (was `combine_qr_codes`) returns a picture** (`RgbaImage`) with the
  codes side by side. It used to return a `QRCode` of raw pixels, which could
  never be encoded.
- **`make check` runs every check**, and CI runs the same: complexity and
  the number of packages are held by baselines that only shrink. Two fuzz
  targets run on ClusterFuzzLite, and every action is pinned by its commit.
- **100 % of lines, functions and regions are tested**, held by
  `make coverage` in CI, and `make bench` also times the reader.
- **The repository is now `beonux/beonux-qr`.** The crate stays `qrc`.
- **Proofs in Lean** for the error correction, the format and version codes,
  the padding and the choice of modes. Tests compare their tables with those
  of the library. The arithmetic behind the check bits is one function now,
  `step`, and Anneal proves it on the compiled Rust code.
- **The documentation is written anew**, and the examples in the README run
  as tests. It said 11 macros where there are 12, named a benchmark crate that
  is not used, and did not mention the program.
- **Every file names its licence**, held by `make licences` in CI. "All rights
  reserved" is gone from the sources; it never fitted an open licence.
- **OpenSSF Scorecard** measures the repository after each merge and weekly.
- **Dependabot no longer merges into `main` by itself.**
- **Fewer packages:** 33 instead of 90 in the lock file. `criterion` made way
  for a small benchmark of our own, and `js-sys` was not used.
- **The shared `docs.yml` is pinned to pipelines v0.0.8**
  (`bc5f32f`) by full commit SHA instead of `@main`, so a change to the
  pipelines default branch no longer reaches this repository's docs
  build unreviewed. v0.0.8 also writes a Content-Security-Policy for
  every Cloudflare-hosted docs site.

## [0.0.8] - 2026-12-06

### Changed

- **`qrcode` 0.14.1 to 0.15.0.** `qrc` re-exports `qrcode::types::QrError`
  as `qrc::QrError`, so that type now comes from `qrcode` 0.15. In 0.15
  `QrError` implements `std::error::Error` only with the `std` feature,
  which `qrc` now turns on; without it `?` into
  `Box<dyn std::error::Error>` stopped compiling.
- **The API docs move to docs.qrclib.com**, on Cloudflare Workers
  instead of GitHub Pages, through the shared `docs.yml` with `host:
  cloudflare`. `/` and `/qrc` answer with a 301 to `/qrc/index.html`,
  every page gets security headers, a missing page gets a 404 status,
  and doc.qrclib.com answers with a 301 to the same path on
  docs.qrclib.com.
- **Workflow permissions.** CI and Release default to `contents:
  read`; only the jobs that write ask for more.

## [0.0.7] - 2026-11-01

### Changed

- **Breaking: the MSRV is now Rust 1.89.0** (was 1.75.0), one floor
  shared with the maintainer's other Rust crates.
- **The MSRV CI job builds on the MSRV.** `rust-toolchain.toml` pins
  `stable`, and rustup prefers that file over the toolchain the job
  installs, so the job had been building on stable. It now sets
  `RUSTUP_TOOLCHAIN` and asserts `rustc --version` first.

## [0.0.6] - 2026-06-25

### Added

- **Structured payload builders** (`payload` module): `vcard::BusinessCard`
  (RFC 6350), `wifi::WifiNetwork`, `mecard::MeCard`, and
  `emvco::MerchantPayment` (EMVCo MPM + CRC-16/CCITT) — dependency-free string
  builders for codes that scanners act on.
- **Offline "art QR" primitives**: `QRCode::to_control_image` (a clean,
  high-contrast control image for a Stable Diffusion QR ControlNet) and
  `QRCode::blend_image` (weaves a background image through the data modules
  while staying scannable), tuned via `BlendOptions`.
- **Module shapes**: `ModuleShape::{Square, RoundedSquare, Circle, Diamond}`
  via `QRCode::with_shape`, for raster and SVG output.
- **Error-correction selection**: `QRCode::with_ec_level` (`EcLevel::{L,M,Q,H}`).
- **WASM bindings** (`wasm` feature): `WasmQRCode` for use from JavaScript.
- Branded business-card example (vCard + centred logo) and a set of focused,
  per-element examples.
- Supply-chain CI: `cargo audit` + `cargo deny`, plus pre-commit hooks for
  secret and large-file scanning.

### Changed

- **BREAKING:** `QRCode::to_png_bytes`, `to_jpg`, `to_jpg_with_quality`, and
  `to_gif` now return `Result<Vec<u8>, image::ImageError>` instead of panicking
  via `.expect(...)`. The `qr_code_to!` macro therefore also yields a `Result`.
  Migration: append `?` or `.unwrap()` at the call site.
- Trimmed the `image` dependency to the required codecs
  (`png`, `jpeg`, `gif`, `ico`), substantially shrinking the dependency tree
  for downstream consumers.
- Minimum Supported Rust Version is now **1.75.0**.

### Fixed

- `QRCode::overlay_image` now renders the code at a usable scale with the
  mandatory 4-module quiet zone and **centres** the overlay, instead of
  rendering at 1px/module and pasting the logo over the top-left finder pattern
  ([#41]). The result is scannable.

### Quality

- 100% test coverage (lines, functions, and regions) and 100% public-item
  documentation; the README was rewritten and verified against the API.

## [0.0.5] - 2024

- Prior releases generated PNG/JPG/GIF/SVG QR codes with colour customisation,
  watermarks, logo overlays, batch generation, and convenience macros.

[0.0.9]: https://github.com/beonux/beonux-qr/compare/v0.0.8...v0.0.9
[0.0.8]: https://github.com/beonux/beonux-qr/compare/v0.0.7...v0.0.8
[0.0.7]: https://github.com/beonux/beonux-qr/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/beonux/beonux-qr/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/beonux/beonux-qr/releases/tag/v0.0.5
[#41]: https://github.com/beonux/beonux-qr/issues/41
