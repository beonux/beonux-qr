<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Security Policy

## Supported versions

Only the latest release gets fixes.

## Reporting a vulnerability

Use [GitHub's private vulnerability reporting](https://github.com/beonux/beonux-qr/security/advisories/new). Do not open a public issue.

Say what happens, with which input and which version, and how to repeat it. One person maintains this project and answers within 14 days. A confirmed fault is fixed in the next release, and the advisory names you if you like.

## What counts

- Data that makes a function run without end or take much more memory than its result needs.
- A panic that the documentation of the function does not name.
- A payload builder that lets a value break out of its field, for example a network name that changes the password.
- A code that a scanner reads as something other than the data.
- The `qrc` program showing its input anywhere but in its output.

## What the crate does and does not do

- No `unsafe` code: `#![forbid(unsafe_code)]`.
- No network and no environment variables. The program reads standard input, writes standard output, and opens one file: the picture behind `--logo`.
- The size of a picture is yours to limit: `to_png(width)` takes four bytes for each pixel of `width * width`. The program allows up to 4096.
- Scanning a code is an act of trust for the person who scans it. The crate does not check where an address leads.

## How it is checked

Tests that reach every line, three fuzz targets, `cargo deny`, `cargo audit` and the Lean proofs in `proofs/` run in CI. [`docs/POLICIES.md`](docs/POLICIES.md) says what each of them covers.
