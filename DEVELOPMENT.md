<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

## What you need

| For | Tool |
| :--- | :--- |
| Everything | Rust, as `rust-toolchain.toml` names it |
| `make check` | [`cargo-deny`](https://crates.io/crates/cargo-deny), [`rust-code-analysis-cli`](https://crates.io/crates/rust-code-analysis-cli), Python 3 |
| `make markdown` | npm |
| `make licences` | [`reuse`](https://reuse.software) |
| `make coverage` | [`cargo-llvm-cov`](https://crates.io/crates/cargo-llvm-cov) |
| `make proofs` | [Lean](https://lean-lang.org) through `elan`; `proofs/lean-toolchain` names the version |
| `make anneal` | [`cargo-anneal`](https://crates.io/crates/cargo-anneal) 0.2.0-alpha.19, then once `cargo anneal setup` (3.7 GB on disk); Linux with `bwrap` |
| `make seeds` | Rust, and a C++ compiler for libFuzzer |
| `make fuzz` | nightly Rust and [`cargo-fuzz`](https://crates.io/crates/cargo-fuzz) |

`make verify-install` installs into `target/stage`, tries the program there and compares the manual page with its help. `scripts/release.sh qrc source` writes the archives of a release into `dist/` and sends nothing.

`pre-commit install --hook-type pre-commit --hook-type pre-push` runs the checks of `.pre-commit-config.yaml`. An editor that knows containers opens `.devcontainer`, which has what `make check` and `make coverage` need.

## Where things are

| Folder | Holds |
| :--- | :--- |
| `src/code/` | The encoder: `bits` (modes and padding), `ecc` (error correction), `place` (the grid), `mask`, and `read`, a reader for the tests |
| `src/render.rs`, `svg.rs`, `terminal.rs` | The outputs |
| `src/compose.rs`, `art.rs` | Logos, watermarks, several codes in one picture, codes in pictures |
| `src/payload/` | Texts for contacts, networks and payments |
| `src/program/` | The program; `options.rs` is the one list of its options, and `make generated` writes the completions and the manual page from it |
| `man/`, `pkg/` | The manual page, and recipes for packages |
| `proofs/QrcProofs/` | The Lean proofs, about models of the functions |
| `proofs/anneal/` | The Anneal proof, about the Rust code of `src/code/step.rs` |
| `fuzz/` | Fuzz targets and the inputs that they start from |

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) follows one text on its way through them.

## Changing something that is proved

The proofs speak of tables and lists that are written in the Lean files. Tests with names like `the_proofs_speak_of_these_tables` compare them with the library. If one of them fails, change the Lean file to match and run `make proofs`; if that fails, the change breaks a promise of the library.

`src/code/step.rs` is different: Anneal reads the file itself. Any change to its arithmetic makes `make anneal` fail until `proofs/anneal/step/Proof.lean` proves the new form. `Spec.lean` says what is promised; change it only when the promise changes.

## Why 100 percent

A code that is wrong is printed a thousand times before somebody scans it. So the limit of `make coverage` is every line and every region, and not a number below it. With 95 percent, each change would need somebody to decide which lines may stay out, and those are the ones for a broken file or a full disk.

A line that no test can reach is written in another way or taken out. The number says only that each line ran. Whether the answer was right is for the tests themselves, the fuzzer and the proofs.

## A release

1. The branch `feat/v<next>` holds everything for the release.
2. Raise `version` in `Cargo.toml` by 0.0.1 and turn `Unreleased` in the changelog into the version with its date. `make names` names every other file that must follow.
3. Start the workflow Release by hand. It is a trial: it builds everything, keeps the files with the run and sends nothing.
4. Merge into `main`, and wait until its checks are green.
5. The maintainer signs and pushes the tag. `release.yml` checks the signature, builds, makes a draft on GitHub and publishes the crate.
