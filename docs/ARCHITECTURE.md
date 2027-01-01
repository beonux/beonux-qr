<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Architecture

One crate with a library and a small program. This is the way of a text through it.

```mermaid
flowchart LR
    accTitle: The way of a text to a picture
    accDescr: The text goes through bits, ecc, place and mask to QrCode, and from there to one of the outputs.
    data([Text]) --> bits --> ecc --> place --> mask --> code([QrCode])
    code --> render[render: PNG, JPEG, GIF]
    code --> svg[svg: SVG]
    code --> terminal[terminal: half blocks]
    code --> design[design: figures, logos, PDF, EPS]
    code --> art[art: codes in pictures]
```

**Figure 1.** The way of a text to a picture. Round boxes are data, square boxes are modules of the library, and an arrow shows what goes from one to the next.

**Terms:** *ecc* is error-correcting code; *EPS* is Encapsulated PostScript; a *module* of a QR code is one of its small squares.

1. **`code::bits`** splits the data into stretches of digits, alphanumeric letters, bytes and, if asked, Kanji (`kanji`, `mode`) so that the row of bits is as short as it can be, picks the smallest version that holds it, and pads it.
2. **`code::ecc`** cuts the row into blocks, adds the Reed-Solomon check words to each and interleaves them.
3. **`code::place`** draws the fixed patterns and puts the codewords in between.
4. **`code::mask`** lays each of the eight patterns over the data and keeps the one with the fewest places that disturb a scanner.
5. **`QrCode`** is the result: the colour of every module, without a border.
6. **`QRCode`** holds data, level and shape and hands them to the drawing functions. All of them add the border of four light modules.
7. **`design`** draws colours, figures, captions and logos. `logo` takes the picture apart from everything else in its file, `code::hidden` counts what it hides, and `print` writes PDF and EPS.

`code::micro` makes Micro QR codes from the same parts, with a grid of its own. `code::split` cuts one text into up to 16 codes. `Wishes` says what a caller asks for beside data and level.

`code::read` turns a `QrCode` back into data. It exists only for tests and fuzzing and reads clean codes, not photographs.

## Decisions

- **Its own encoder.** Up to 0.0.8 the crate used `qrcode`. With an encoder of its own, each step can be tested, fuzzed and proved, and fewer packages come in.
- **Finder patterns are always solid.** In circles or diamonds many scanners did not find them.
- **The program reads only standard input.** Command lines are visible to other programs, and a Wi-Fi code holds a password.
- **No benchmark crate.** `benches/qrc.rs` times each step by itself, which keeps the number of packages down.
