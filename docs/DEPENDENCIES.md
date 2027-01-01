<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Dependencies

What this repository takes from elsewhere, and why. `make dependencies` fails when a package has no reason here, when a reason is left over, and when a lock file names more packages than [dependency-baseline.txt](../dependency-baseline.txt) allows.

## In the program

| Package | Why it is there |
| :--- | :--- |
| `image` | Holds a finished code as a picture and writes PNG, JPEG, GIF and ICO. Only these four formats are switched on. |
| `miniz_oxide` | Makes the data smaller before it goes into a code. |
| `wasm-bindgen` | Only with the feature `wasm`: lets a web page call the library. |

## Not in the program

| Package | Why it is there |
| :--- | :--- |
| `libfuzzer-sys` | Only for `fuzz/`, never in the program: it feeds the readers made-up input. |
| `rqrr` | Only for `readers/`, never in the program: it reads our codes, as a reader that somebody else wrote. It brings six small packages with it. The maintainer said yes by name on 2027-01-01. |

## For the checks only

`make markdown` runs [markdownlint-cli2](https://github.com/DavidAnson/markdownlint-cli2), which the standard of the portfolio asks for. It brings 88 packages from npm. Each is held by its checksum in `.github/markdownlint/package-lock.json`, none of their scripts is run, and none of them gets into the crate or the program. KaTeX is held at 0.18.2 or later, because of [GHSA-238p-pmpm-9mq7](https://github.com/advisories/GHSA-238p-pmpm-9mq7). The maintainer said yes by name on 2027-01-01.

## Something new

A new package needs the maintainer's yes by name, before it is added. The questions are: does the standard library do it, does a package that is already here do it, and how much would it take to write it here?
