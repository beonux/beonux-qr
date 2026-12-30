<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

## What you need

| For | Tool |
| :--- | :--- |
| Everything | Rust, as `rust-toolchain.toml` names it |
| `make check` | [`cargo-deny`](https://crates.io/crates/cargo-deny), [`rust-code-analysis-cli`](https://crates.io/crates/rust-code-analysis-cli), Python 3 |
| `make licences` | [`reuse`](https://reuse.software) |
| `make coverage` | [`cargo-llvm-cov`](https://crates.io/crates/cargo-llvm-cov) |
| `make proofs` | [Lean](https://lean-lang.org) through `elan`; `proofs/lean-toolchain` names the version |
| `make anneal` | [`cargo-anneal`](https://crates.io/crates/cargo-anneal) 0.2.0-alpha.19, then once `cargo anneal setup` (3.7 GB on disk); Linux with `bwrap` |
| `make seeds` | Rust, and a C++ compiler for libFuzzer |
| `make fuzz` | nightly Rust and [`cargo-fuzz`](https://crates.io/crates/cargo-fuzz) |

## Where things are

| Folder | Holds |
| :--- | :--- |
| `src/code/` | The encoder: `bits` (modes and padding), `ecc` (error correction), `place` (the grid), `mask`, and `read`, a reader for the tests |
| `src/render.rs`, `svg.rs`, `terminal.rs` | The outputs |
| `src/compose.rs`, `art.rs` | Logos, watermarks, several codes in one picture, codes in pictures |
| `src/payload/` | Texts for contacts, networks and payments |
| `src/main.rs` | The program |
| `proofs/QrcProofs/` | The Lean proofs, about models of the functions |
| `proofs/anneal/` | The Anneal proof, about the Rust code of `src/code/step.rs` |
| `fuzz/` | Fuzz targets and the inputs that they start from |

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) follows one text on its way through them.

## Changing something that is proved

The proofs speak of tables and lists that are written in the Lean files. Tests with names like `the_proofs_speak_of_these_tables` compare them with the library. If one of them fails, change the Lean file to match and run `make proofs`; if that fails, the change breaks a promise of the library.

`src/code/step.rs` is different: Anneal reads the file itself. Any change to its arithmetic makes `make anneal` fail until `proofs/anneal/step/Proof.lean` proves the new form. `Spec.lean` says what is promised; change it only when the promise changes.

## A release

1. The branch `feat/v<next>` holds everything for the release.
2. Raise `version` in `Cargo.toml` by 0.0.1, turn `Unreleased` in the changelog into the version with its date, and update `CITATION.cff`.
3. Merge it into `main` with green CI.
4. The maintainer signs and pushes the tag; `release.yml` builds and publishes.
