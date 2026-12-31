<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0002: The program reads standard input only

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Every program on a computer can read the command lines of the others. A code for Wi-Fi holds a password.

## Decision

`qrc` takes the text from standard input. There is no option for it.

## What follows

- `printf '…' | qrc` is a little longer to type.
- The text can still stand in the history of the shell. A file or a password manager avoids that.
