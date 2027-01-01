# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Made by `qrc --print`: change src/program/options.rs and run `make generated`.
complete -c qrc -f
complete -c qrc -l format -d 'Default: terminal on a terminal, else svg' -x -a 'svg png pdf eps terminal'
complete -c qrc -l size -d 'Width of an SVG or a PNG, default 512' -x -a '256 512 1024 2048'
complete -c qrc -l width -d 'Width of a PDF or an EPS, default 50' -x -a '20 30 50 100'
complete -c qrc -l level -d 'How much may be damaged, default M' -x -a 'L M Q H'
complete -c qrc -l strongest -d 'A higher level if the code stays as small'
complete -c qrc -l least-version -d 'No smaller code than this, 1 to 40' -x -a '1 2 5 10'
complete -c qrc -l micro -d 'A Micro QR code, for up to 35 digits'
complete -c qrc -l kanji -d 'Write Japanese in about half the room'
complete -c qrc -l shape -d 'The small squares' -x -a 'square rounded circle diamond'
complete -c qrc -l eyes -d 'The three large squares' -x -a 'square rounded'
complete -c qrc -l ink -d 'The dark colour, such as #1d1d1f' -x -a '#000000 #1d1d1f #3e429a'
complete -c qrc -l paper -d 'The light colour, or none to see through' -x -a 'none #ffffff #f3f3ff'
complete -c qrc -l palette -d 'Colours of Beonux or macOS' -x -a 'black beonux-dusk beonux-porcelain beonux-blue beonux-indigo beonux-slate beonux-rose beonux-coral beonux-gilt beonux-green beonux-graphite macos-blue macos-purple macos-pink macos-red macos-orange macos-yellow macos-green macos-mint macos-teal macos-cyan macos-indigo macos-brown macos-gray'
complete -c qrc -l logo -d 'A PNG or JPEG for the middle' -r -F
complete -c qrc -l outline -d 'The figure that the code becomes' -x -a 'none circle heart hexagon shield bubble beonux'
complete -c qrc -l caption -d 'A line below, such as "Scan to play"' -x
complete -c qrc -l title -d 'What a screen reader says' -x
complete -c qrc -l print -d 'Completions or the manual, and no code' -x -a 'bash zsh fish powershell manual'
complete -c qrc -s h -l help -d 'Show the options'
complete -c qrc -l version -d 'Show the version'
