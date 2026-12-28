// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `qrc`: text in, QR code out.
//!
//! The text comes only from standard input. What stands in a command line
//! can be read by every program on the computer, and a Wi-Fi code holds a
//! password.

use qrc::{EcLevel, ModuleShape, QRCode};
use std::io::{self, IsTerminal, Read, Write};
use std::process::ExitCode;

const HELP: &str = "\
Reads text from standard input and writes it as a QR code.

Usage: qrc [OPTIONS] < TEXT

  --format svg|png|terminal    default: terminal on a terminal, else svg
  --size PIXELS                width and height of the picture, default 512
  --level L|M|Q|H              error correction, default M
  --shape square|rounded|circle|diamond
  --help, --version

One line ending at the end of the text is left out.
";

/// The largest code holds 7089 characters, all digits.
const MOST: u64 = 7089;

/// The widest picture: 4096 by 4096 pixels take 64 MiB while drawing.
const WIDEST: u32 = 4096;

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Svg,
    Png,
    Terminal,
}

struct Options {
    format: Option<Format>,
    size: u32,
    level: EcLevel,
    shape: ModuleShape,
}

/// The value called `name` in `choices`.
fn choose<T: Copy>(option: &str, name: &str, choices: &[(&str, T)]) -> Result<T, String> {
    let found = choices.iter().find(|(n, _)| *n == name);
    found.map(|(_, value)| *value).ok_or_else(|| {
        let names: Vec<&str> = choices.iter().map(|(n, _)| *n).collect();
        format!("{option} is one of {}, not \"{name}\"", names.join(", "))
    })
}

fn size(value: &str) -> Result<u32, String> {
    let size = value.parse().ok();
    size.filter(|s| (1..=WIDEST).contains(s))
        .ok_or_else(|| format!("--size is 1 to {WIDEST}, not \"{value}\""))
}

/// Sets one option.
fn set(options: &mut Options, option: &str, value: &str) -> Result<(), String> {
    match option {
        "--format" => options.format = Some(format(value)?),
        "--size" => options.size = size(value)?,
        "--level" => options.level = level(value)?,
        "--shape" => options.shape = shape(value)?,
        _ => return Err(format!("unknown option \"{option}\"")),
    }
    Ok(())
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        format: None,
        size: 512,
        level: EcLevel::M,
        shape: ModuleShape::Square,
    };
    for pair in args.chunks(2) {
        if !pair[0].starts_with("--") {
            return Err("the text comes from standard input".to_string());
        }
        let value = pair.get(1).ok_or(format!("{} needs a value", pair[0]))?;
        set(&mut options, &pair[0], value)?;
    }
    Ok(options)
}

fn format(name: &str) -> Result<Format, String> {
    use Format::{Png, Svg, Terminal};
    choose(
        "--format",
        name,
        &[("svg", Svg), ("png", Png), ("terminal", Terminal)],
    )
}

fn level(name: &str) -> Result<EcLevel, String> {
    use EcLevel::{H, L, M, Q};
    choose("--level", name, &[("L", L), ("M", M), ("Q", Q), ("H", H)])
}

fn shape(name: &str) -> Result<ModuleShape, String> {
    use ModuleShape::{Circle, Diamond, RoundedSquare, Square};
    let names = [
        ("square", Square),
        ("rounded", RoundedSquare),
        ("circle", Circle),
        ("diamond", Diamond),
    ];
    choose("--shape", name, &names)
}

/// The text, without the line ending that `echo` adds.
fn read(input: impl Read) -> Result<Vec<u8>, String> {
    let mut text = Vec::new();
    let read = input.take(MOST + 3).read_to_end(&mut text);
    read.map_err(|e| format!("cannot read the text: {e}"))?;
    if text.last() == Some(&b'\n') {
        text.pop();
        if text.last() == Some(&b'\r') {
            text.pop();
        }
    }
    if text.is_empty() {
        return Err("no text on standard input".to_string());
    }
    Ok(text)
}

fn draw(text: Vec<u8>, options: &Options, terminal: bool) -> Result<Vec<u8>, String> {
    let default = if terminal {
        Format::Terminal
    } else {
        Format::Svg
    };
    let format = options.format.unwrap_or(default);
    if format == Format::Png && terminal {
        return Err("a PNG does not belong on a terminal: add > code.png".to_string());
    }
    let code = QRCode::new(text)
        .with_ec_level(options.level)
        .with_shape(options.shape);
    code.try_to_qrcode().map_err(|e| e.to_string())?;
    match format {
        Format::Svg => Ok(code.to_svg(options.size).into_bytes()),
        Format::Terminal => Ok(code.to_terminal().into_bytes()),
        Format::Png => code.to_png_bytes(options.size).map_err(|e| e.to_string()),
    }
}

fn run(args: &[String]) -> Result<Vec<u8>, String> {
    match args.first().map(String::as_str) {
        Some("--help") => Ok(HELP.into()),
        Some("--version") => Ok(concat!("qrc ", env!("CARGO_PKG_VERSION"), "\n").into()),
        _ => {
            let options = parse(args)?;
            draw(
                read(io::stdin().lock())?,
                &options,
                io::stdout().is_terminal(),
            )
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let written = run(&args).and_then(|bytes| {
        let mut out = io::stdout().lock();
        let done = out.write_all(&bytes).and_then(|()| out.flush());
        done.map_err(|e| format!("cannot write the code: {e}"))
    });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = writeln!(io::stderr(), "qrc: {message}");
            ExitCode::FAILURE
        }
    }
}
