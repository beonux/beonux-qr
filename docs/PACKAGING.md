<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Packaging QRC

For people who make a package for a distribution. The library is a crate, and a distribution needs it only for programs that use it. This page is about the program `qrc`, which there is since QRC 0.0.9. [`pkg/`](../pkg/) has recipes for Arch Linux, Debian and Ubuntu, Fedora and Red Hat Enterprise Linux, and Homebrew on macOS. Before each release, CI builds the package on each of these systems, installs it, uses it and takes it away.

## What you take

A release has these files, and `SHA256SUMS` over all of them:

| File | What it is |
| :--- | :--- |
| `qrc-VERSION.tar.gz` | The source, as Git has it at the tag |
| `qrc-VERSION-crates.tar.gz` | Every crate it needs. Unpack it after the source, over it. Then nothing is fetched |
| `TARGET.tar.gz` | The program for 21 targets, with the README, the licences, the manual page and the completions. On most of them nothing is run before a release |
| `qrc-VERSION.spdx.json`, `qrc-VERSION.cdx.json` | The list of parts, with licences and checksums, as SPDX and as CycloneDX |
| `PKGBUILD`, `qrc.rb` | The recipes for Arch and for Homebrew, with the checksums of this release |

## Check where it comes from

The tag is signed with the owner's key. The keys that count are those of [the owner's account on GitHub](https://github.com/sebastienrousseau.keys).

```sh
git tag -v v0.0.10
sha256sum -c SHA256SUMS
gh attestation verify qrc-0.0.10.tar.gz --repo beonux/beonux-qr
```

The last line asks GitHub whether our release workflow built the file.

## Where it is

No collection has the package yet, so there is no badge of [Repology](https://repology.org) in the README. It comes when two collections have it.

There is no image for containers: `TARGET.tar.gz` for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` holds one program that is linked statically, so it needs no library of the image that you copy it into.

## Licence

`MIT OR Apache-2.0`, both in `LICENSES/`. `make deny` holds the list of licences that a crate may have, in [`deny.toml`](../deny.toml).

## What it needs

Rust 1.85 or later, that of Debian Stable, and make. To run it needs the C library only. [The policies](POLICIES.md#minimum-toolchain) say when the oldest Rust goes up.

## Build and test without a network

```bash
tar xf qrc-0.0.10.tar.gz
tar xf qrc-0.0.10-crates.tar.gz
cd qrc-0.0.10
CARGO_NET_OFFLINE=true make build
cargo test --frozen
make install PREFIX=/usr DESTDIR=/the/folder/of/your/package
```

Please keep `Cargo.lock`. The build uses `--locked`, and only these versions are tested.

## Where the files go

| File below the prefix | What it is |
| :--- | :--- |
| `bin/qrc` | The program. It opens no connection, and no file but the one behind `--logo` |
| `share/man/man1/qrc.1` | The manual page |
| `share/bash-completion/completions/`, `share/fish/vendor_completions.d/`, `share/zsh/site-functions/` | What each shell offers on Tab |
| `share/licenses/beonux-qr/` | The licences. The recipes add `crates.txt`, with the licence text of every crate inside the program, as most of them ask |

`make verify-install` compares an installation with this list.
