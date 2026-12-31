<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Contributing

Thank you for helping. Small corrections can go straight into a pull request. Please open an [issue](https://github.com/beonux/beonux-qr/issues) first for a new public function, a dependency or a change in what a code looks like.

## Before you open a pull request

1. Fork the repository and make a branch.
2. Change the code, and add a test that fails without the change.
3. Run `make check` and `make coverage`. If you touch the error correction, the format codes or the choice of modes, run `make proofs` too. [`DEVELOPMENT.md`](DEVELOPMENT.md) says what they need.
4. Add a line to `CHANGELOG.md` under `Unreleased` if users will notice the change.
5. Sign off your commits (`git commit -s`). With that you state the [Developer Certificate of Origin](https://developercertificate.org).

## What we look at

- Every line, function and region is reached by a test. There are no exceptions to that number.
- No function grows past the limits of `scripts/complexity_check.py`, and no new dependency comes in without a reason.
- Sentences are short and say what is so. A number in the documentation comes from a run that others can repeat.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org).

By taking part you accept the [Code of Conduct](CODE_OF_CONDUCT.md). What you contribute is licensed under Apache-2.0 OR MIT, like the rest.
