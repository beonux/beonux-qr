<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0004: A design goes around the code, never over it

- **Status:** Proposed
- **Date:** 2026-12-31
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

People want codes in the shape of a heart or of their mark, in their colours. Many tools cut the code to the shape or lay a picture over
it, and count on error correction to repair the damage. What is left can then take less dirt and wear.

## Decision

- A figure is filled with modules that mean nothing. The code stands in it whole, with four light modules around it.
- The letter b of Beonux is the exception that keeps the rule: it is the code itself. A code larger than its text is filled up with bits
  that a scanner skips. They are chosen, by solving linear equations, so that every module in the hole is light. Nothing is taken away,
  and every block of the error correction is right. The code stands on its head, so that its corner without an eye meets the stem.
- The ink is darker than the paper by at least 4.5 to 1. A lighter accent is made darker in its own hue; a palette that breaks the rule
  is refused.
- The outer corners of the three large squares stay sharp. Only their inside may be round.

## How it was tried

On 2026-12-31, on an Apple M1 Pro with macOS 27.3:

- The strict reader `rqrr` read 672 of 672 pictures: 6 figures and none, 4 shapes of modules, 2 kinds of eyes, 3 texts, at 4, 6, 8 and 10 pixels
  for each module.
- With round outer corners it missed up to 47 of 84, and with rings all 84. Neither is offered.
- The reader of macOS (Vision) read 136 of 136 pictures, among them all 24 palettes.
- No printed code was tried with the camera of a phone.

## What follows

- The code is smaller in a figure than alone. Print it larger.
- The letter b holds 18 characters, or a web address of up to 27, whose host is written in capitals (RFC 3986 says that it is the same).
  Its error correction is the level L, about 7 percent: a clean print, not a floor sticker.
- The bits that fill the code are not the two bytes that ISO/IEC 18004 names for it. A scanner stops reading before them.
- The outer corners of the b are round, with a radius of 5 modules in eyes of 7, because the mark is. Apple Vision and ZXing read it;
  `rqrr` 0.10 does not, because it takes the place of the code from the corners of its eyes. At 6 modules ZXing begins to fail too.
- The stem of the b touches the code, so one corner has no light border.
- The letter b follows the mark of Beonux. The licence of the code does not cover the mark: it is for Beonux only.
- A test compares every module of every figure and palette with the plain code.
