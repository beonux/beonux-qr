<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0005: A logo takes half of the repair at most

- **Status:** Proposed
- **Date:** 2027-01-01
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

A logo in the middle hides modules. The error correction repairs them, as it repairs dirt and scratches. Most libraries lay the logo
over the code and leave it to the caller to ask for a high level. Whether the code can still be read then depends on luck: on the size of the
logo, on the text, and on which blocks the hidden modules belong to.

## Decision

- The library leaves the field of the logo empty and counts, block by block, how many codewords it hides.
- It hides at most half of what each block can repair. The other half stays for dirt, glare and a bent label.
- When the level cannot bear it, the next higher one of the same version is taken, and then the next version. Only when nothing is left
  is the logo refused.
- The field is at most a quarter of the code wide, has an odd number of modules on each side and lies in the middle. So it
  never reaches the three eyes or the two dotted lines between them.
- A figure and a Micro QR code take no logo. A figure has no room in the middle, and the small codes have nothing to spare.
- A logo is a PNG or a JPEG of up to 4 MiB and 4096 pixels a side. It is kept at 512 pixels at most, and nothing else of the file, such
  as the place where a photograph was taken, goes into the picture.

## How it was tried

- A test turns every module of a field around, for all 160 pairs of version and level, and counts the codewords that changed. It is the
  number that the library counts.
- `make readers` reads codes with a logo: 12 of 12 sharp, blurred, at half size, turned by 12 degrees and with noise, and 6 of 12 with a
  strong shadow (rqrr 0.12, 2027-01-01).
- No printed logo was tried with the camera of a phone.

## What follows

- A code with a logo is larger than without one. That is the price, and it is paid before printing.
- The caller cannot make the logo larger. Whoever wants that draws it over the code with `overlaid_with`, where nothing is counted.
