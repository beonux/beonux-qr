// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The program `qrc`, from standard input to standard output.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::{EcLevel, ModuleShape, QRCode};
use std::io::Write as _;
use std::process::{Command, Output, Stdio};

fn qrc(args: &[&str], text: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_qrc"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // It may stop before it has read everything.
    let _ = child.stdin.take().unwrap().write_all(text);
    child.wait_with_output().unwrap()
}

fn refused(args: &[&str], text: &[u8]) -> String {
    let output = qrc(args, text);
    assert!(!output.status.success() && output.stdout.is_empty());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn it_writes_what_the_library_draws() {
    let code = QRCode::from_string("Café".to_string());
    assert_eq!(
        qrc(&[], "Café".as_bytes()).stdout,
        code.to_svg(512).as_bytes()
    );
    let output = qrc(&["--format", "png", "--size", "200"], "Café\r\n".as_bytes());
    assert_eq!(output.stdout, code.to_png_bytes(200).unwrap());
    let output = qrc(&["--format", "terminal"], "Café\n".as_bytes());
    assert_eq!(output.stdout, code.to_terminal().as_bytes());
}

#[test]
fn every_level_and_shape_has_a_name() {
    use EcLevel::{H, L, M, Q};
    use ModuleShape::{Circle, Diamond, RoundedSquare, Square};
    for (name, level) in [("L", L), ("M", M), ("Q", Q), ("H", H)] {
        let code = QRCode::new(b"level".to_vec()).with_ec_level(level);
        assert_eq!(
            qrc(&["--level", name], b"level").stdout,
            code.to_svg(512).as_bytes()
        );
    }
    for (name, shape) in [
        ("square", Square),
        ("rounded", RoundedSquare),
        ("circle", Circle),
        ("diamond", Diamond),
    ] {
        let code = QRCode::new(b"shape".to_vec()).with_shape(shape);
        assert_eq!(
            qrc(&["--shape", name], b"shape").stdout,
            code.to_svg(512).as_bytes()
        );
    }
}

#[test]
fn a_mistake_is_named() {
    assert_eq!(refused(&[], b""), "qrc: no text on standard input\n");
    assert_eq!(refused(&[], b"\n"), "qrc: no text on standard input\n");
    assert_eq!(refused(&[], &[b'a'; 9000]), "qrc: data too long\n");
    assert_eq!(refused(&["--size"], b"a"), "qrc: --size needs a value\n");
    assert_eq!(
        refused(&["--size", "0"], b"a"),
        "qrc: --size is 1 to 4096, not \"0\"\n"
    );
    assert_eq!(
        refused(&["--level", "X"], b"a"),
        "qrc: --level is one of L, M, Q, H, not \"X\"\n"
    );
    assert_eq!(
        refused(&["--format", "pdf"], b"a"),
        "qrc: --format is one of svg, png, terminal, not \"pdf\"\n"
    );
    assert_eq!(
        refused(&["--shape", "star"], b"a"),
        "qrc: --shape is one of square, rounded, circle, diamond, not \"star\"\n"
    );
    assert_eq!(
        refused(&["--colour", "red"], b"a"),
        "qrc: unknown option \"--colour\"\n"
    );
    let message = refused(&["secret"], b"a");
    assert_eq!(
        message, "qrc: the text comes from standard input\n",
        "and is not repeated"
    );
}

#[test]
fn it_explains_itself() {
    assert!(String::from_utf8(qrc(&["--help"], b"").stdout)
        .unwrap()
        .starts_with("Reads text"));
    let version = concat!("qrc ", env!("CARGO_PKG_VERSION"), "\n");
    assert_eq!(qrc(&["--version"], b"").stdout, version.as_bytes());
}

#[test]
fn a_closed_pipe_is_an_error_not_a_crash() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_qrc"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    child.stdin.take().unwrap().write_all(b"text").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.starts_with(b"qrc: cannot write the code"));
}

#[test]
fn help_is_given_wherever_it_is_asked_for() {
    let help = qrc(&["--help"], b"").stdout;
    for args in [
        &["-h"][..],
        &["--size", "100", "--help"],
        &["--shape", "-h"],
    ] {
        assert_eq!(qrc(args, b"").stdout, help, "{args:?}");
    }
}

#[test]
fn a_value_may_follow_an_equals_sign() {
    let joined = qrc(&["--format=png", "--size=100"], b"a");
    let apart = qrc(&["--format", "png", "--size", "100"], b"a");
    assert!(joined.status.success());
    assert_eq!(joined.stdout, apart.stdout);
    assert_eq!(
        refused(&["--size="], b"a"),
        "qrc: --size is 1 to 4096, not \"\"\n"
    );
}

/// Linux passes any bytes on; macOS does too, Windows has its own form.
#[cfg(unix)]
#[test]
fn an_argument_that_is_no_text_is_an_error_not_a_crash() {
    use std::os::unix::ffi::OsStrExt;
    let output = Command::new(env!("CARGO_BIN_EXE_qrc"))
        .arg(std::ffi::OsStr::from_bytes(b"--\xff"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.starts_with(b"qrc: unknown option"));
}

#[test]
fn a_picture_too_small_to_scan_is_refused() {
    // "a" takes 21 modules and 8 of border: two pixels each are 58.
    assert_eq!(
        refused(&["--format", "png", "--size", "57"], b"a"),
        "qrc: a scanner needs --size 58 or more for this text\n"
    );
    assert!(qrc(&["--format", "png", "--size", "58"], b"a")
        .status
        .success());
    // An SVG has no pixels: it is enlarged without loss.
    assert!(qrc(&["--format", "svg", "--size", "10"], b"a")
        .status
        .success());
}

#[test]
fn a_design_has_an_option_for_each_part() {
    use qrc::design::{Design, Eyes, Outline, Palette};
    let design = Design {
        palette: Palette::named("beonux-dusk").unwrap(),
        outline: Outline::Beonux,
        eyes: Eyes::Rounded,
        modules: None,
        caption: "Scan me".to_string(),
        ..Design::default()
    };
    let expected = QRCode::from_string("text".to_string())
        .designed(&design)
        .unwrap();
    let mut args = vec![
        "--palette=beonux-dusk",
        "--outline=beonux",
        "--eyes=rounded",
        "--caption=Scan me",
    ];
    assert_eq!(qrc(&args, b"text").stdout, expected.to_svg(512).as_bytes());
    args.push("--format=png");
    assert_eq!(
        qrc(&args, b"text").stdout,
        expected.to_png_bytes(512).unwrap()
    );
    args.push("--size=80");
    assert!(refused(&args, b"text").contains("a scanner needs --size"));
}

#[test]
fn a_design_that_cannot_be_drawn_says_why() {
    let names = refused(&["--palette", "plaid"], b"text");
    assert!(names.contains("beonux-dusk") && names.contains("macos-blue"));
    assert!(refused(&["--outline", "cat"], b"text").contains("heart"));
    assert!(refused(&["--eyes", "cat"], b"text").contains("rounded"));
    assert!(refused(&["--caption", "é"], b"text").contains("cannot show"));
    let terminal = ["--caption", "x", "--format", "terminal"];
    assert!(refused(&terminal, b"text").contains("> code.svg"));
}
