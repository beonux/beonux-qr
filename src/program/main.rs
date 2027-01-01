// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `qrc`: text in, QR code out.
//!
//! The text comes only from standard input. What stands in a command line
//! can be read by every program on the computer, and a Wi-Fi code holds a
//! password.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod options;
mod words;

use options::{parse, Format, Options};
use qrc::design::{Artwork, Design};
use qrc::{EcLevel, QRCode};
use std::io::{self, IsTerminal, Read, Write};
use std::process::ExitCode;

/// The largest code holds 7089 characters, all digits.
const MOST: u64 = 7089;

/// The light border on both sides of a code, in modules.
const BORDER: usize = 8;

/// The width of a picture, in pixels, and of a print, in millimetres.
const SIZE: u32 = 512;
const WIDTH: f64 = 50.0;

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

/// The format, and nothing asked for that it does not have.
fn format(options: &Options, terminal: bool) -> Result<Format, String> {
    let default = if terminal {
        Format::Terminal
    } else {
        Format::Svg
    };
    let format = options.format.unwrap_or(default);
    let name = match format {
        Format::Png => "a PNG",
        Format::Pdf => "a PDF",
        Format::Eps => "an EPS",
        Format::Svg | Format::Terminal => "",
    };
    if terminal && !name.is_empty() {
        let end = name[name.len() - 3..].to_lowercase();
        return Err(format!(
            "{name} does not belong on a terminal: add > code.{end}"
        ));
    }
    check_measures(options, matches!(format, Format::Pdf | Format::Eps))?;
    Ok(format)
}

/// A print has a width in millimetres, and a picture a size in pixels.
fn check_measures(options: &Options, print: bool) -> Result<(), String> {
    let wrong = match (print, options.size, options.width) {
        (true, Some(_), _) => "--size is for an SVG or a PNG: a print takes --width",
        (false, _, Some(_)) => "--width is for a PDF or an EPS: a picture takes --size",
        _ => return Ok(()),
    };
    Err(wrong.to_string())
}

fn draw(text: Vec<u8>, options: &Options, terminal: bool) -> Result<Vec<u8>, String> {
    let format = format(options, terminal)?;
    let mut code = QRCode::new(text).with_wishes(options.wishes);
    code.ec_level = options.level.unwrap_or(EcLevel::M);
    code.shape = options.shape.unwrap_or_default();
    match (format, &options.design) {
        (Format::Terminal, Some(_)) => {
            Err("a terminal shows no design: add > code.svg".to_string())
        }
        (Format::Terminal | Format::Svg | Format::Png, None) => plain(&code, format, options),
        (_, design) => {
            let mut design: Design = design.clone().unwrap_or_default();
            design.modules = options.shape;
            let picture = code.designed(&design).map_err(|e| e.to_string())?;
            write(&picture, format, options)
        }
    }
}

/// A code without a design.
fn plain(code: &QRCode, format: Format, options: &Options) -> Result<Vec<u8>, String> {
    let size = options.size.unwrap_or(SIZE);
    let modules = code.try_to_qrcode().map_err(|e| e.to_string())?.width();
    match format {
        Format::Terminal => Ok(code.to_terminal().into_bytes()),
        Format::Png => {
            #[allow(clippy::cast_precision_loss)] // at most 185
            wide_enough(size, (modules + BORDER) as f64)?;
            png(code.to_png_bytes(size))
        }
        _ => Ok(code.to_svg(size).into_bytes()),
    }
}

fn png<E>(picture: Result<Vec<u8>, E>) -> Result<Vec<u8>, String> {
    picture.or(Err("the picture cannot be drawn".to_string()))
}

fn write(picture: &Artwork, format: Format, options: &Options) -> Result<Vec<u8>, String> {
    let (size, width) = (options.size.unwrap_or(SIZE), options.width.unwrap_or(WIDTH));
    match format {
        Format::Png => {
            wide_enough(size, picture.modules_wide())?;
            png(picture.to_png_bytes(size))
        }
        Format::Pdf => picture.to_pdf(width).map_err(|e| e.to_string()),
        Format::Eps => picture.to_eps(width).map_err(|e| e.to_string()),
        _ => Ok(picture.to_svg(size).into_bytes()),
    }
}

fn run(args: &[String]) -> Result<Vec<u8>, String> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return Ok(words::help().into());
    }
    if args.first().is_some_and(|a| a == "--version") {
        return Ok(concat!("qrc ", env!("CARGO_PKG_VERSION"), "\n").into());
    }
    let options = parse(args)?;
    if let Some(what) = options.print {
        return Ok(words::print(what).into());
    }
    let text = read(&mut io::stdin().lock())?;
    draw(text, &options, io::stdout().is_terminal())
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
        for (name, end) in [("pdf", "a PDF"), ("eps", "an EPS")] {
            let refused = drawn(&["--format", name], true).unwrap_err();
            assert!(refused.starts_with(end) && refused.ends_with(name));
        }
        assert!(drawn(&[], false).unwrap().starts_with(b"<"));
        assert!(drawn(&["--width", "9"], false).is_err(), "for a print");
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
        let mut nothing = Options::default();
        (nothing.format, nothing.size) = (Some(Format::Png), Some(0));
        assert!(draw(b"text".to_vec(), &nothing, false).is_err());
        let too_long = draw(vec![b'a'; 3000], &nothing, false);
        assert_eq!(too_long.unwrap_err(), "data too long");
    }
}
