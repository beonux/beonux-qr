<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Plan of QRC

As of 31 December 2026. Version 0.0.8 is on crates.io. The branch `night/2026-12-31` holds the next one, with an encoder of its own and the program `qrc`; the [changelog](../CHANGELOG.md) lists what changed.

## Done for 0.0.9

| What | Shown by |
| :--- | :--- |
| An encoder of its own, versions 1 to 40 | read back at all levels, the fuzz target `encode`, [Lean proofs](../proofs/QrcProofs/), `make anneal` |
| Codes with the light border that scanners need | [scannable.rs](../tests/scannable.rs) |
| The program `qrc` | [program.rs](../tests/program.rs), `make verify-install` |
| Rust 1.85, that of Debian Stable | the CI job "Oldest Rust" |
| Recipes for Arch and Debian, a list of parts, a release on trial | [PACKAGING.md](PACKAGING.md) |

## Left

| What | Why it is open |
| :--- | :--- |
| A printed code in front of a camera | every test reads the picture itself |
| Kanji mode, structured append, Micro QR | nobody has asked for them yet |

## What the owner decides

- When 0.0.9 comes out. Every file names it already, because the commit of the last trial release is the one that gets the tag.
- The tag. It builds the files, makes a draft on GitHub and publishes the crate, which cannot be taken back.
