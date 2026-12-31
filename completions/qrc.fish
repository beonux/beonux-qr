# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
complete -c qrc -f
complete -c qrc -l format -d 'What to write' -x -a 'svg png terminal'
complete -c qrc -l size -d 'Width and height in pixels' -x -a '256 512 1024 2048'
complete -c qrc -l level -d 'How much may be damaged' -x -a 'L M Q H'
complete -c qrc -l shape -d 'Shape of the small squares' -x -a 'square rounded circle diamond'
complete -c qrc -l outline -d 'Figure that the code becomes' -x -a 'none circle heart hexagon shield bubble beonux'
complete -c qrc -l palette -d 'Colours' -x -a 'black beonux-dusk beonux-porcelain beonux-blue beonux-indigo beonux-slate beonux-rose beonux-coral beonux-gilt beonux-green beonux-graphite macos-blue macos-purple macos-pink macos-red macos-orange macos-yellow macos-green macos-mint macos-teal macos-cyan macos-indigo macos-brown macos-gray'
complete -c qrc -l eyes -d 'The three large squares' -x -a 'square rounded'
complete -c qrc -l caption -d 'A line below the code' -x
complete -c qrc -s h -l help -d 'Show the options'
complete -c qrc -l version -d 'Show the version'
