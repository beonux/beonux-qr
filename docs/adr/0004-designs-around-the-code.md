<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0004: A figure is the code, and nothing lies over it

- **Status:** Proposed
- **Date:** 2026-12-31
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

People want codes in the shape of a heart or of their mark, in their colours. Many tools cut the code to the shape or lay a picture over
it, and count on error correction to repair the damage. What is left can then take less dirt and wear.

## Decision

- A figure is solid ink, and the code flows through it as light modules. Every module with data is there. Around it light modules that
  mean nothing go on to the edge, so that no square shows. Each of the three eyes has a light ring, by which a scanner finds it.
- All figures share one style. A line is as wide as a module and ends half as round as it could, and its bends follow φ, the golden
  ratio. An eye is round inside, with a radius of its side over φ², and keeps its outer corners. Up to 0.0.9 lines were 1/φ of a module
  wide and eyes were round outside too.
- The letter b has a hole, and nothing is taken away for it. A code larger than its text is filled up with bits that a scanner skips.
  They are chosen, by solving linear equations, so that every module in the hole is light, and every block of the error correction is
  right. The code stands on its head, so that its corner without an eye meets the stem.
- The ink is darker than the paper by at least 4.5 to 1. A lighter accent is made darker in its own hue; a palette that breaks the rule
  is refused.
- A code without a figure keeps what the standard asks for: four light modules around it, and eyes with sharp outer corners.

## How it was tried

On 2026-12-31, on an Apple M1 Pro with macOS 27.3, with the readers Apple Vision, ZXing (zxing-cpp) and `rqrr` 0.10. Each picture of a
figure was read sharp, small (220 pixels), tilted and blurred as SVG, and once as PNG.

| Pictures | Vision | ZXing | `rqrr` |
| :--- | ---: | ---: | ---: |
| The five figures: 3 patterns, 2 palettes, 3 texts | 447 of 450 | 442 of 450 | none |
| The b in black: 3 patterns, 3 addresses | 45 of 45 | 45 of 45 | none |
| The b in porcelain: the same | 35 of 45 | 45 of 45 | none |
| Without a figure: 4 shapes, 2 kinds of eyes, 3 texts, 4 sizes | not tried | not tried | 96 of 96 |
| Without a figure: all 24 palettes, and 16 with the 4 shapes | 40 of 40 | not tried | not tried |

- What was missed of the five figures was blurred hearts, and small circles and hexagons with a long text.
- Softer lines cost scans of the b in colours. Of 32 pictures each, all with lines and different texts, Vision read 20 in dusk, 27 in indigo and
  19 in porcelain, and all 32 in black. With smaller bends it read 126 of 128. The owner saw both and chose the softer ones.
- The table is about the drawings of 0.0.9. On 2027-01-01 an iPhone read those five figures from a screen and not the b. All figures
  were then drawn anew, with outer corners on their eyes, and the hole of the b became smaller: 27 percent of the code instead of 39.
  The phone read the new b 3 of 3 times from a screen, and the figures from paper. It read one with the larger hole as often, but
  `rqrr` read that one 0 of 6 times with a shadow across it, and this one 6 of 6. The owner saw both and chose this one.
  [Codes in front of a phone](../CAMERAS.md) has the numbers, and what was not tried.

## What follows

- A figure is for a poster, a card or a screen. Where every scan counts, take the code without a figure.
- A figure has no light border of four modules, which ISO/IEC 18004 asks for. Its eyes are round inside and keep their outer
  corners: `rqrr` takes the place of a code from them, and read no figure while they were round.
- The code is smaller in a figure than alone. Print it larger.
- The letter b holds 21 characters, or 30 in a web address without a path, whose host is written in capitals (RFC 3986 says that it is the same).
  Its error correction is the level L, about 7 percent: a clean print, not a floor sticker. In colours it wants a straight scan.
- The bits that fill the code are not the two bytes that ISO/IEC 18004 names for it. A scanner stops reading before them.
- The letter b follows the mark of Beonux. The licence of the code does not cover the mark: it is for Beonux only.
- A test compares every module of every figure and palette with the plain code, except at the round corners of the
  eyes and of their light rings. Those modules hold no data.
