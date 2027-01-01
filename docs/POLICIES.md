<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Policies

## Minimum toolchain

The Rust of Debian Stable, now 1.85. It is written as `rust-version` in `Cargo.toml`, and CI builds with exactly Debian's 1.85.1. It rises when Debian Stable does, and the changelog names it. A dependency that needs more stays at its last version that does not.

## Versions

Versions go up in steps of 0.0.1. Cargo treats every `0.0.x` as different from the others, so an update is always your own decision. The changelog marks changes that can break a build.

## Output

A code always holds exactly the data that it was given. Which modules are dark may change between releases, when a smaller code or a better mask is found. Do not compare pictures byte for byte across versions.

## Panics

A function that can panic says so under "Panics" in its documentation. The drawing functions panic when the data is too long for any code; `try_to_qrcode` tells you beforehand.

## Dependencies

Two direct ones: `image` with only the formats PNG, JPEG, GIF and ICO, and `miniz_oxide`; `wasm-bindgen` comes in only with the feature `wasm`. `dependency-baseline.txt` holds the number of packages in the lock files, and CI fails when it grows. `miniz_oxide` stays at the version that `png` takes, so that there is one copy. `cargo deny` checks licences, sources and known faults.

## Platforms

CI runs the tests on Linux, macOS and Windows. The release also builds for the targets in `release.yml`; on most of those nothing is run.

## What each check covers

| Check | Covers | Does not cover |
| :--- | :--- | :--- |
| Unit and integration tests | Every line, function and region; all 160 pairs of version and level read back | A camera and a printed code |
| Fuzz target `encode` | Random data at every level, read back | Pictures |
| Fuzz target `draw` | The drawing functions with random sizes and data | Whether a scanner reads the result |
| Fuzz target `payment` | Payment fields, refused or read back as given | Whether a bank accepts the payment |
| Comparison with qrcodegen | The modules of all 160 pairs of version and level, for bytes | Digits, letters and mixed texts |
| Lean proofs, Anneal | See below | The drawing, which mask is chosen, the order of the blocks |
| `cargo deny`, `cargo audit` | Known faults, licences and sources of dependencies | Unknown faults |

## What is proved

The files in `proofs/QrcProofs/` state it exactly; in words:

- `Field`, `Laws`: the multiplication through tables is the multiplication of the field, for all pairs, and obeys its laws.
- `Checks`: a block with its check words is zero at every root of the generator, for any data and any length, for 5 to 30 check words: every number that a QR code or a Micro QR code has.
- `Codes`: three wrong bits never turn one format or version into another, nor one format of a Micro QR code, and the padding brings every row to exactly the codewords there are.
- `Masks`: each of the eight masks begins again after twelve modules, both ways, which the library relies on; and a mask laid twice leaves every module as it was.
- `Modes`: for any data, the length that the library counts on is that of the cheapest split into modes. The step from that length back to the split is tested, not proved.

The proofs are about models of the Rust functions, written by hand. Tests compare the tables and lists in them with those of the library; that the loops do the same is checked by reading and by tests.

One function is proved without a model. `step` in `src/code/step.rs` is the arithmetic behind the tables of the field and the check bits of formats and versions. Anneal reads what the compiler makes of it and proves, for every polynomial of up to 32 bits, that it takes exactly one step of the division and leaves a rest that the next step can take; and that no input at all makes it panic. Anneal is experimental and lists what it trusts: the compiler's own output, its model of Rust, and Lean. Its model has no pointers, so the functions that work on lists stay with the models above.
