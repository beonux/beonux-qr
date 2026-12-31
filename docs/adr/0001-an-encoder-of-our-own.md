<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0001: An encoder of our own

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Up to version 0.0.8 the crate `qrcode` made the codes, and this one drew them. A fault in a code could then be found here and mended only elsewhere.

## Decision

`src/code/` makes the codes itself: the split into digits, letters and bytes, the check words, the places and the mask.

## What follows

- Each step is tested, fuzzed and read back, and Lean holds the arithmetic on a model.
- One package less comes in.
- Whoever changes the standard's tables has to change the proofs as well.
