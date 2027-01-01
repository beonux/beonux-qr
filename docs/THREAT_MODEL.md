<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Threat model

QRC turns text into pictures. It opens no connection, and the encoder reads no file. The text and the logo may still come from somebody else, and a wrong code sends people to the wrong place.

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | A code that says something else than the text | Every version and level is read back, and a fuzz target does the same with random data | [encode](../fuzz/fuzz_targets/encode.rs), [scannable.rs](../tests/scannable.rs) |
| T2 | A name that slips a field of its own into a payload, such as a second password into the code for a Wi-Fi | The signs with a meaning are escaped; a payment field that is too long is refused | `a_hidden_wifi_with_a_password_is_escaped`, `a_long_merchant_name_never_sets_the_amount` and others, [payloads.rs](../tests/payloads.rs), and the fuzz target [payment](../fuzz/fuzz_targets/payment.rs) |
| T3 | Other programs read a password from the command line | `qrc` takes the text from standard input only | [main.rs](../src/program/main.rs) |
| T4 | A text or a size that fills the memory | The program stops reading behind the longest code, and draws at most 4096 by 4096 pixels. In the library, `try_to_qrcode` says that a text is too long | `a_mistake_is_named`, [program.rs](../tests/program.rs) |
| T5 | Memory that is read or written wrongly | `#![forbid(unsafe_code)]` | the compiler |
| T6 | A package from outside brings something bad | Two direct dependencies, a count that may not grow, `cargo deny` and `cargo audit` | [dependency-baseline.txt](../dependency-baseline.txt), [deny.toml](../deny.toml) |

## What is not stopped

- **A text that lies.** A code with the address of a fraud is a right code. Look at a text from outside before you print it.
- **A large picture in the library.** The width that you ask for is the width that is drawn. Set a limit of your own when the number comes from outside.
- **Panics.** The functions that draw panic when a text is too long. [The policies](POLICIES.md#panics) say so; ask `try_to_qrcode` first.
- **A logo from outside.** You decode it, with the `image` crate or another, before QRC sees it.
- **A code that nobody can scan.** Codes mixed into pictures depend on the picture.

[`SECURITY.md`](../SECURITY.md) says how to report a fault in private.
