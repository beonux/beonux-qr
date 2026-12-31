# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
_qrc() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    case ${COMP_WORDS[COMP_CWORD - 1]} in
    --format)
        mapfile -t COMPREPLY < <(compgen -W 'svg png terminal' -- "$word")
        return
        ;;
    --size)
        mapfile -t COMPREPLY < <(compgen -W '256 512 1024 2048' -- "$word")
        return
        ;;
    --level)
        mapfile -t COMPREPLY < <(compgen -W 'L M Q H' -- "$word")
        return
        ;;
    --shape)
        mapfile -t COMPREPLY < <(compgen -W 'square rounded circle diamond' -- "$word")
        return
        ;;
    esac
    mapfile -t COMPREPLY < <(compgen -W '--format --size --level --shape -h --help --version' -- "$word")
}
complete -F _qrc qrc
