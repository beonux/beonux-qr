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

- The code is smaller in a figure than alone: in the letter b it takes about two thirds of the width. Print it larger.
- The letter b follows the mark of Beonux. The licence of the code does not cover the mark: it is for Beonux only.
- A test compares every module of every figure and palette with the plain code.
