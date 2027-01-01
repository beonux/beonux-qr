// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The help, the completions and the option part of the manual page, all made
//! from the one list of options.

use crate::options::{Opt, Value, OPTIONS};

const HEAD: &str = "\
Reads text from standard input and writes it as a QR code.

Usage: qrc [OPTIONS] < TEXT

";

const FOOT: &str = "
  -h, --help                   Show this
  --version                    Show the version

A value may also follow an equals sign: --size=1024.

One line ending at the end of the text is left out.
";

/// Longer lists than this are not shown in the help.
const FEW: usize = 8;

fn offers(option: &Opt) -> Vec<&'static str> {
    match &option.value {
        Value::Of(names) => names(),
        Value::Like(_, some) => some.to_vec(),
        Value::Nothing | Value::File => Vec::new(),
    }
}

/// What stands behind the name of an option in the help.
fn label(option: &Opt) -> String {
    match &option.value {
        Value::Nothing => String::new(),
        Value::File => " FILE".to_string(),
        Value::Like(kind, _) => format!(" {kind}"),
        Value::Of(names) if names().len() > FEW => " NAME".to_string(),
        Value::Of(names) => format!(" {}", names().join("|")),
    }
}

pub fn help() -> String {
    let line = |option: &Opt| {
        let left = format!("  {}{}", option.name, label(option));
        if left.len() > 29 {
            return format!("{left}\n{:31}{}\n", "", option.what);
        }
        format!("{left:31}{}\n", option.what)
    };
    let all: String = OPTIONS.iter().map(line).collect();
    format!("{HEAD}{all}{FOOT}")
}

const NOTE: &str = "\
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Made by `qrc --print`: change src/program/options.rs and run `make generated`.
";

/// What `--print` writes.
pub fn print(what: &str) -> String {
    match what {
        "manual" => manual(),
        "bash" => bash(),
        "zsh" => zsh(),
        "fish" => fish(),
        _ => powershell(),
    }
}

/// Inside single quotes, where a shell reads nothing but the quote itself.
fn quoted(words: &str) -> String {
    format!("'{}'", words.replace('\'', "'\\''"))
}

fn bash() -> String {
    let case = |option: &Opt| {
        let (name, offers) = (option.name, offers(option).join(" "));
        let fill = match &option.value {
            Value::Nothing => return String::new(),
            Value::File => "compgen -f -- \"$word\"".to_string(),
            _ if offers.is_empty() => return format!("    {name}) return ;;\n"),
            _ => format!("compgen -W {} -- \"$word\"", quoted(&offers)),
        };
        format!(
            "    {name})\n        mapfile -t COMPREPLY < <({fill})\n        return\n        ;;\n"
        )
    };
    let cases: String = OPTIONS.iter().map(case).collect();
    let names: Vec<&str> = OPTIONS.iter().map(|option| option.name).collect();
    format!(
        "{NOTE}_qrc() {{\n    COMPREPLY=()\n    local word=${{COMP_WORDS[COMP_CWORD]}}\n    \
         case ${{COMP_WORDS[COMP_CWORD - 1]}} in\n{cases}    esac\n    \
         mapfile -t COMPREPLY < <(compgen -W '{} -h --help --version' -- \"$word\")\n}}\n\
         complete -o filenames -F _qrc qrc\n",
        names.join(" ")
    )
}

fn zsh() -> String {
    let line = |option: &Opt| {
        let value = match &option.value {
            Value::Nothing => String::new(),
            Value::File => ":file:_files".to_string(),
            _ if offers(option).is_empty() => ":words:".to_string(),
            _ => format!(":value:({})", offers(option).join(" ").replace('#', "\\#")),
        };
        let all = format!("{}[{}]{value}", option.name, option.what);
        format!("    {} \\\n", quoted(&all))
    };
    let lines: String = OPTIONS.iter().map(line).collect();
    format!(
        "#compdef qrc\n{NOTE}_arguments \\\n{lines}    '-h[Show the options]' \\\n    \
         '--help[Show the options]' \\\n    '--version[Show the version]' \\\n    && return 0\n"
    )
}

fn fish() -> String {
    let line = |option: &Opt| {
        let value = match &option.value {
            Value::Nothing => String::new(),
            Value::File => " -r -F".to_string(),
            _ if offers(option).is_empty() => " -x".to_string(),
            _ => format!(" -x -a {}", quoted(&offers(option).join(" "))),
        };
        let name = option.name.trim_start_matches('-');
        format!(
            "complete -c qrc -l {name} -d {}{value}\n",
            quoted(option.what)
        )
    };
    let lines: String = OPTIONS.iter().map(line).collect();
    format!(
        "{NOTE}complete -c qrc -f\n{lines}complete -c qrc -s h -l help -d 'Show the options'\n\
         complete -c qrc -l version -d 'Show the version'\n"
    )
}

fn powershell() -> String {
    let line = |(name, what, offers): (&str, &str, Vec<&str>)| {
        let offers: Vec<String> = offers.iter().map(|word| format!("'{word}'")).collect();
        let what = what.replace('\'', "''");
        format!(
            "    '{name}' = @{{ What = '{what}'; Offers = @({}) }}\n",
            offers.join(", ")
        )
    };
    let all = OPTIONS
        .iter()
        .map(|option| (option.name, option.what, offers(option)));
    let more = [
        ("-h", "Show the options"),
        ("--help", "Show the options"),
        ("--version", "Show the version"),
    ];
    let all = all.chain(more.map(|(name, what)| (name, what, Vec::new())));
    let lines: String = all.map(line).collect();
    format!("{NOTE}$qrcOptions = [ordered]@{{\n{lines}}}\n{POWERSHELL}")
}

const POWERSHELL: &str = r"Register-ArgumentCompleter -Native -CommandName qrc -ScriptBlock {
    param($word, $line, $cursor)
    $before = @($line.CommandElements | Where-Object { $_.Extent.EndOffset -lt $cursor })
    $option = $qrcOptions[$before[-1].Extent.Text]
    $offers = if ($option.Offers) { $option.Offers } else { $qrcOptions.Keys }
    $offers | Where-Object { $_ -like ($word + '*') } | ForEach-Object {
        $what = if ($qrcOptions[$_]) { $qrcOptions[$_].What } else { $_ }
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $what)
    }
}
";

/// The manual page.
fn manual() -> String {
    let dashes = |words: &str| words.replace('-', "\\-");
    let entry = |option: &Opt| {
        let (name, more) = (dashes(option.name), option.more.join("\n"));
        let head = match &option.value {
            Value::Nothing => format!(".B {name}"),
            Value::Of(names) if names().len() <= FEW => {
                format!(".BR \"{name} \" {{ {} }}", names().join(" | "))
            }
            _ => format!(".BI {name} \"{}\"", label(option)),
        };
        format!(".TP\n{head}\n{more}\n")
    };
    let options: String = OPTIONS.iter().map(entry).collect();
    let head = include_str!("head.1").replace("VERSION", env!("CARGO_PKG_VERSION"));
    format!("{head}{options}{}", include_str!("foot.1"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Compares a file with what it is made from. `make generated` sets
    /// `QRC_WRITE` and writes it.
    fn same(path: &str, wanted: &str) {
        let path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("QRC_WRITE").is_some() {
            fs::write(&path, wanted).unwrap();
        }
        let there = fs::read_to_string(&path).unwrap();
        assert!(there == wanted, "{path} is old: run `make generated`");
    }

    #[test]
    fn the_completions_offer_what_the_options_are() {
        let files = [
            ("bash", "qrc.bash"),
            ("zsh", "_qrc"),
            ("fish", "qrc.fish"),
            ("powershell", "qrc.ps1"),
        ];
        for (shell, file) in files {
            same(&format!("completions/{file}"), &print(shell));
        }
    }

    #[test]
    fn the_manual_page_says_what_the_options_are() {
        same("man/qrc.1", &print("manual"));
    }

    #[test]
    fn the_help_fits_a_terminal() {
        let help = help();
        assert!(
            help.lines().all(|line| line.chars().count() <= 80),
            "{help}"
        );
        assert!(OPTIONS.iter().all(|option| help.contains(option.name)));
    }
}
