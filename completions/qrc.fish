# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
complete -c qrc -f
complete -c qrc -l format -d 'What to write' -x -a 'svg png terminal'
complete -c qrc -l size -d 'Width and height in pixels' -x -a '256 512 1024 2048'
complete -c qrc -l level -d 'How much may be damaged' -x -a 'L M Q H'
complete -c qrc -l shape -d 'Shape of the small squares' -x -a 'square rounded circle diamond'
complete -c qrc -s h -l help -d 'Show the options'
complete -c qrc -l version -d 'Show the version'
