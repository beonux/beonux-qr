<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Governance

QRC has one maintainer, [Sebastien Rousseau](https://github.com/sebastienrousseau), who decides what goes in, makes the releases and has the last word.

- **Changes** go through a pull request with green CI, the maintainer's own too. Nobody pushes to `main`.
- **Larger changes** (public functions, dependencies, the minimum toolchain) start as an issue, so that the reasons are written down before the code.
- **Releases** go up in steps of 0.0.1, as signed tags.
- **More maintainers** are welcome. Someone who has brought in several good changes and reviews with care can be asked to join.

One maintainer is a risk for those who depend on the crate. The licences let anyone carry it on, and everything needed to build and check it is in this repository.

Changes to this file go through a pull request like any other.
