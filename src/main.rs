// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `qrc`: text in, QR code out.
//!
//! The text comes only from standard input. What stands in a command line
//! can be read by every program on the computer, and a Wi-Fi code holds a
//! password.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::design::{Design, Eyes, Outline, Palette};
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

  --outline circle|heart|hexagon|shield|bubble|beonux
                               the figure that the code becomes
  --palette NAME               such as beonux-dusk or macos-blue; a wrong
                               name lists them all
  --eyes square|rounded        the three large squares
  --caption WORDS              a line below, such as \"Scan to play\"

  -h, --help                   show this
  --version

A value may also follow an equals sign: --size=1024.

One line ending at the end of the text is left out.
";

/// The largest code holds 7089 characters, all digits.
const MOST: u64 = 7089;

/// The widest picture: 4096 by 4096 pixels take 64 MiB while drawing.
const WIDEST: u32 = 4096;

/// The light border on both sides of a code, in modules.
const BORDER: usize = 8;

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
    shape: Option<ModuleShape>,
    /// Set by the first option that a plain code does not have.
    design: Option<Design>,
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

/// The options that take a value.
const WITH_VALUE: [&str; 8] = [
    "--format",
    "--size",
    "--level",
    "--shape",
    "--outline",
    "--palette",
    "--eyes",
    "--caption",
];

/// Sets one option of [`WITH_VALUE`].
fn set(options: &mut Options, option: &str, value: &str) -> Result<(), String> {
    match option {
        "--format" => options.format = Some(format(value)?),
        "--size" => options.size = size(value)?,
        "--level" => options.level = level(value)?,
        "--shape" => options.shape = Some(shape(value)?),
        _ => return decorate(options.design.get_or_insert_default(), option, value),
    }
    Ok(())
}

/// Sets one option of a [`Design`].
fn decorate(design: &mut Design, option: &str, value: &str) -> Result<(), String> {
    match option {
        "--outline" => design.outline = choose(option, value, &Outline::ALL)?,
        "--eyes" => design.eyes = choose(option, value, &Eyes::ALL)?,
        "--palette" => {
            let named = |name| Palette::named(name).map(|palette| (name, palette));
            let all: Vec<_> = Palette::names().filter_map(named).collect();
            design.palette = choose(option, value, &all)?;
        }
        _ => design.caption = value.to_string(),
    }
    Ok(())
}

/// `--name=value` as two arguments, like `--name value`.
fn apart(args: &[String]) -> Vec<&str> {
    let mut words = Vec::new();
    for arg in args {
        match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => words.extend([name, value]),
            _ => words.push(arg.as_str()),
        }
    }
    words
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        format: None,
        size: 512,
        level: EcLevel::M,
        shape: None,
        design: None,
    };
    for pair in apart(args).chunks(2) {
        if !pair[0].starts_with("--") {
            return Err("the text comes from standard input".to_string());
        }
        let name = pair[0];
        if !WITH_VALUE.contains(&name) {
            return Err(format!("unknown option \"{name}\""));
        }
        let value = pair.get(1).ok_or(format!("{name} needs a value"))?;
        set(&mut options, name, value)?;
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
fn read(input: &mut dyn Read) -> Result<Vec<u8>, String> {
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

/// A scanner needs at least two pixels for each module.
fn wide_enough(size: u32, modules: f64) -> Result<(), String> {
    let least = modules * 2.0;
    if f64::from(size) < least {
        return Err(format!(
            "a scanner needs --size {least} or more for this text"
        ));
    }
    Ok(())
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
        .with_shape(options.shape.unwrap_or(ModuleShape::Square));
    if let Some(design) = &options.design {
        let mut design = design.clone();
        design.modules = options.shape;
        return draw_design(&code, &design, format, options.size);
    }
    match format {
        Format::Png => plain_png(&code, options.size),
        _ => plain(&code, format, options.size),
    }
}

/// An SVG, or the code for a terminal.
fn plain(code: &QRCode, format: Format, size: u32) -> Result<Vec<u8>, String> {
    code.try_to_qrcode().map_err(|e| e.to_string())?;
    let text = match format {
        Format::Terminal => code.to_terminal(),
        _ => code.to_svg(size),
    };
    Ok(text.into_bytes())
}

fn plain_png(code: &QRCode, size: u32) -> Result<Vec<u8>, String> {
    let modules = code.try_to_qrcode().map_err(|e| e.to_string())?.width();
    #[allow(clippy::cast_precision_loss)] // at most 185
    wide_enough(size, (modules + BORDER) as f64)?;
    png(code.to_png_bytes(size))
}

fn png<E>(picture: Result<Vec<u8>, E>) -> Result<Vec<u8>, String> {
    picture.or(Err("the picture cannot be drawn".to_string()))
}

fn draw_design(
    code: &QRCode,
    design: &Design,
    format: Format,
    size: u32,
) -> Result<Vec<u8>, String> {
    if format == Format::Terminal {
        return Err("a terminal shows no design: add > code.svg".to_string());
    }
    let picture = code.designed(design).map_err(|e| e.to_string())?;
    if format == Format::Svg {
        return Ok(picture.to_svg(size).into_bytes());
    }
    wide_enough(size, picture.modules_wide())?;
    png(picture.to_png_bytes(size))
}

fn run(args: &[String]) -> Result<Vec<u8>, String> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return Ok(HELP.into());
    }
    match args.first().map(String::as_str) {
        Some("--version") => Ok(concat!("qrc ", env!("CARGO_PKG_VERSION"), "\n").into()),
        _ => {
            let options = parse(args)?;
            draw(
                read(&mut io::stdin().lock())?,
                &options,
                io::stdout().is_terminal(),
            )
        }
    }
}

fn main() -> ExitCode {
    // An argument that is no text matches no option, and is named as one.
    let args = std::env::args_os().skip(1);
    let args: Vec<String> = args.map(|a| a.to_string_lossy().into_owned()).collect();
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

#[cfg(test)]
mod tests {
    use super::*;

    struct Broken;

    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("unplugged"))
        }
    }

    fn drawn(args: &[&str], terminal: bool) -> Result<Vec<u8>, String> {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        draw(b"text".to_vec(), &parse(&args).unwrap(), terminal)
    }

    #[test]
    fn a_text_that_cannot_be_read_is_an_error() {
        assert_eq!(
            read(&mut Broken).unwrap_err(),
            "cannot read the text: unplugged"
        );
    }

    #[test]
    fn one_line_ending_is_left_out() {
        for text in ["text", "text\n", "text\r\n"] {
            assert_eq!(read(&mut text.as_bytes()).unwrap(), b"text");
        }
        assert_eq!(read(&mut &b"a\n\n"[..]).unwrap(), b"a\n");
        assert!(read(&mut &b"\n"[..]).is_err());
    }

    #[test]
    fn a_terminal_gets_letters_and_never_a_png() {
        let letters = QRCode::from_string("text".to_string()).to_terminal();
        assert_eq!(drawn(&[], true).unwrap(), letters.as_bytes());
        let refused = drawn(&["--format", "png"], true).unwrap_err();
        assert!(refused.contains("> code.png"));
        assert!(drawn(&[], false).unwrap().starts_with(b"<"));
        assert!(drawn(&["--format", "png"], false)
            .unwrap()
            .starts_with(b"\x89PNG"));
        let design = ["--caption", "Scan me"];
        assert!(drawn(&design, false).unwrap().starts_with(b"<"));
        assert!(drawn(&design, true).unwrap_err().contains("> code.svg"));
        assert!(drawn(&["--format", "svg"], true).unwrap().starts_with(b"<"));
    }

    #[test]
    fn a_picture_that_cannot_be_written_is_an_error() {
        let nothing = Options {
            format: Some(Format::Png),
            size: 0,
            level: EcLevel::M,
            shape: None,
            design: None,
        };
        assert!(draw(b"text".to_vec(), &nothing, false).is_err());
        let too_long = draw(vec![b'a'; 3000], &nothing, false);
        assert_eq!(too_long.unwrap_err(), "data too long");
    }
}
