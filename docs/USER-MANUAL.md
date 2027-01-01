<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# User manual (qrc)

`qrc` writes a text as a QR code. It is a program for the terminal, and it needs no network. For the library see [the page on docs.rs](https://docs.rs/qrc).

## A first code

```sh
printf 'https://example.com' | qrc
```

The code stands in the terminal, ready for the camera of a phone. The text always comes from standard input. Other programs can read the command lines of a computer, and a code for Wi-Fi holds a password.

## A picture

```sh
printf 'https://example.com' | qrc --format svg > code.svg
printf 'https://example.com' | qrc --format png --size 1024 > code.png
```

Take SVG for a page or for print, as it is sharp at every size. Take PNG where SVG does not work.

| Option | What it does | Without it |
| :--- | :--- | :--- |
| `--format svg`, `png`, `pdf`, `eps`, `terminal` | What to write. Only SVG and the letters go to a terminal | `terminal`, or `svg` when the output goes to a file |
| `--size PIXELS` | Width and height, with the light border that a scanner needs. The most is 4096. A PNG too small to scan is an error | 512 |
| `--width MM` | The width of a PDF or an EPS, 1 to 5000 millimetres | 50 |
| `--level L`, `M`, `Q`, `H` | How much may be damaged: about 7, 15, 25 or 30 percent. More makes the code larger | `M` |
| `--shape square`, `rounded`, `circle`, `diamond` | The shape of the small squares | `square`; in a figure `rounded`, lines that flow into each other |
| `--outline circle`, `heart`, `hexagon`, `shield`, `bubble`, `beonux` | The figure that the code becomes. The b is for Beonux only, and holds 21 characters, or 30 in a web address without a path | `none` |
| `--palette NAME` | The colours, such as `beonux-dusk` or `macos-blue`. A wrong name lists them all | `black` |
| `--eyes square`, `rounded` | The three large squares of a code without a figure. In a figure they are always round | `square` |
| `--caption WORDS` | A line below, up to 24 letters, digits and simple signs | none |
| `--ink COLOUR`, `--paper COLOUR` | Colours of your own, such as `'#1d1d1f'`. `--paper none` leaves the ground clear. Too little contrast is an error | black on white |
| `--logo FILE` | A PNG or a JPEG in the middle. The code grows until it can bear it | none |
| `--title WORDS` | What a screen reader says for the picture | the caption, or "QR code" |
| `--strongest` | The highest level that makes the code no larger | the level as it is |
| `--least-version N` | A code of this version, 1 to 40, or larger, so that several have the same size | as small as it can be |
| `--kanji` | Japanese letters in 13 bits each. Some readers show them wrong | UTF-8 |
| `--micro` | A Micro QR code, for a very small part. The camera of an iPhone did not read it | off |
| `--print bash`, `zsh`, `fish`, `powershell`, `manual` | Writes the completions for a shell, or the manual page | |
| `-h`, `--help`, `--version` | Show the options, or the version | |

bash, zsh, fish and PowerShell offer the options and their values on Tab.

## A design

```sh
printf 'https://example.com' | qrc --outline heart --palette macos-pink --caption 'Scan to play' > play.svg
```

Say in the caption what a scan does: "Get the app" is better than a bare code. The caption stands in the command line, so put no secret there. The code is smaller inside a figure: print the picture larger, so that the code itself is still 2 cm wide.

## For a printer

```sh
printf 'https://example.com' | qrc --format pdf --width 30 > label.pdf
```

A PDF or an EPS holds shapes and not pixels, so it is sharp on every printer, and it is as wide as you say. Most printers ask for PDF; some older programs take only EPS.

## A logo

```sh
printf 'https://example.com' | qrc --logo mark.png > code.svg
```

A logo hides a part of the code. `qrc` counts what it hides and takes a stronger and larger code, so that the logo never uses more than half of what the code can repair. Its size is fixed for that reason. A figure and a Micro QR code take no logo.

## Codes for a phone

A phone knows what to do with some texts:

| For | Text |
| :--- | :--- |
| A page | `https://example.com` |
| Wi-Fi | `WIFI:T:WPA;S:Home;P:secret;;` |
| A letter | `mailto:somebody@example.com` |
| A call | `tel:+441632960000` |
| A text message | `SMSTO:+441632960000:JOIN` |
| A place | `geo:51.500700,-0.124600` |
| A transfer in euro | The library writes it, with every field checked: `payload::sepa` |
| An authenticator app | `otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP&issuer=Example` |
| A product | `https://id.example.com/01/09506000134352` (GS1 Digital Link) |

In the name or the password of a Wi-Fi, write `\` before `\`, `;`, `,`, `:` and `"`.

A shell keeps what you type. To leave no password there, put the text in a file and write `qrc < file`.

## When a code cannot be scanned

- Leave the light border around it, and do not cut it away.
- Print it at least 2 cm wide. A long text needs more, because its squares are smaller.
- Take a higher `--level` where dirt may cover a part. For a logo, `--logo` does it for you.
- Keep it dark on light. Some scanners do not read light on dark.

## Messages

`qrc` ends with 0 when the code is written, and with 1 when something is wrong. The reason goes to standard error. A code holds up to 7,089 digits, or 2,953 bytes, at the level L.
