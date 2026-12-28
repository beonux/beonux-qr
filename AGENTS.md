<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Working on QRC with an AI agent

These rules hold for everyone. They are the ones that are easily broken by a machine.

- Versions go up by 0.0.1. Never propose anything else.
- Work goes to `feat/v<next>` or a branch of its own, never to `main`.
- A change of behaviour comes with its test in the same commit, and the test was seen to fail first.
- Run `make check`, `make coverage` and `make proofs` before you say that something is done, and name what you did not run.
- `complexity-baseline.txt` and `dependency-baseline.txt` only shrink.
- `sorry`, `admit`, `axiom` and `native_decide` stay out of the proofs.
- Say "proved" only for what a theorem in `proofs/` states.
- Examples in the README run as tests. Numbers in it come from a run, with the computer and the date.
- Do not publish, tag, force push, or change the public API or the minimum toolchain unless the maintainer asks for it.
