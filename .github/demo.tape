# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# The demo of the README. `make demo` builds the program and records it with
# vhs (https://github.com/charmbracelet/vhs). It uses no network.
Output .github/demo.gif

Require printf

Set Shell bash
Set FontSize 16
Set Width 960
Set Height 540
Set Padding 24
Set TypingSpeed 45ms

Hide
Type `PATH="$PWD/target/release:$PATH"; PS1='$ '; cd "$(mktemp -d)"; clear`
Enter
Show

Type "printf 'https://example.com' | qrc"
Enter
Sleep 3s
Type "clear"
Enter
Type "printf 'https://example.com' | qrc --outline heart --caption 'Scan to play' > play.svg"
Enter
Sleep 1s
Type "printf 'WIFI:T:WPA;S:Guests;P:correct horse;;' | qrc --level Q"
Enter
Sleep 4s
