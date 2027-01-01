# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Made by `qrc --print`: change src/program/options.rs and run `make generated`.
_qrc() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    case ${COMP_WORDS[COMP_CWORD - 1]} in
    --format)
        mapfile -t COMPREPLY < <(compgen -W 'svg png pdf eps terminal' -- "$word")
        return
        ;;
    --size)
        mapfile -t COMPREPLY < <(compgen -W '256 512 1024 2048' -- "$word")
        return
        ;;
    --width)
        mapfile -t COMPREPLY < <(compgen -W '20 30 50 100' -- "$word")
        return
        ;;
    --level)
        mapfile -t COMPREPLY < <(compgen -W 'L M Q H' -- "$word")
        return
        ;;
    --least-version)
        mapfile -t COMPREPLY < <(compgen -W '1 2 5 10' -- "$word")
        return
        ;;
    --shape)
        mapfile -t COMPREPLY < <(compgen -W 'square rounded circle diamond' -- "$word")
        return
        ;;
    --eyes)
        mapfile -t COMPREPLY < <(compgen -W 'square rounded' -- "$word")
        return
        ;;
    --ink)
        mapfile -t COMPREPLY < <(compgen -W '#000000 #1d1d1f #3e429a' -- "$word")
        return
        ;;
    --paper)
        mapfile -t COMPREPLY < <(compgen -W 'none #ffffff #f3f3ff' -- "$word")
        return
        ;;
    --palette)
        mapfile -t COMPREPLY < <(compgen -W 'black beonux-dusk beonux-porcelain beonux-blue beonux-indigo beonux-slate beonux-rose beonux-coral beonux-gilt beonux-green beonux-graphite macos-blue macos-purple macos-pink macos-red macos-orange macos-yellow macos-green macos-mint macos-teal macos-cyan macos-indigo macos-brown macos-gray' -- "$word")
        return
        ;;
    --logo)
        mapfile -t COMPREPLY < <(compgen -f -- "$word")
        return
        ;;
    --outline)
        mapfile -t COMPREPLY < <(compgen -W 'none circle heart hexagon shield bubble beonux' -- "$word")
        return
        ;;
    --caption) return ;;
    --title) return ;;
    --print)
        mapfile -t COMPREPLY < <(compgen -W 'bash zsh fish powershell manual' -- "$word")
        return
        ;;
    esac
    mapfile -t COMPREPLY < <(compgen -W '--format --size --width --level --strongest --least-version --micro --kanji --shape --eyes --ink --paper --palette --logo --outline --caption --title --print -h --help --version' -- "$word")
}
complete -o filenames -F _qrc qrc
