// SPDX-FileCopyrightText: 2022-2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Every option once: its name, its values, its words and what it does. The
//! help, the manual page and the completions are made from this list.

use qrc::design::{Design, Eyes, Logo, Outline, Palette, Rgb};
use qrc::{EcLevel, ModuleShape, Wishes};
use std::io::Read as _;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Svg,
    Png,
    Pdf,
    Eps,
    Terminal,
}

/// What the command line asks for.
#[derive(Default)]
pub struct Options {
    pub format: Option<Format>,
    /// In pixels.
    pub size: Option<u32>,
    /// In millimetres.
    pub width: Option<f64>,
    pub level: Option<EcLevel>,
    pub shape: Option<ModuleShape>,
    pub wishes: Wishes,
    /// Set by the first option that a plain code does not have.
    pub design: Option<Design>,
    /// They win over the palette, wherever they stand.
    ink: Option<Rgb>,
    /// `None` inside for a clear ground.
    paper: Option<Option<Rgb>>,
    /// What to print instead of a code.
    pub print: Option<&'static str>,
}

impl Options {
    fn design(&mut self) -> &mut Design {
        self.design.get_or_insert_default()
    }
}

/// What stands behind the name of an option.
pub enum Value {
    Nothing,
    /// One of these words.
    Of(fn() -> Vec<&'static str>),
    /// Something of this kind, such as one of these.
    Like(&'static str, &'static [&'static str]),
    /// The name of a file.
    File,
}

pub struct Opt {
    pub name: &'static str,
    pub value: Value,
    /// For the help and for completions.
    pub what: &'static str,
    /// For the manual page, each sentence on a line of its own.
    pub more: &'static [&'static str],
    set: fn(&mut Options, &str) -> Result<(), String>,
}

/// The widest picture: 4096 by 4096 pixels take 64 MiB while drawing.
const WIDEST: u32 = 4096;

const FORMATS: [(&str, Format); 5] = [
    ("svg", Format::Svg),
    ("png", Format::Png),
    ("pdf", Format::Pdf),
    ("eps", Format::Eps),
    ("terminal", Format::Terminal),
];
const LEVELS: [(&str, EcLevel); 4] = [
    ("L", EcLevel::L),
    ("M", EcLevel::M),
    ("Q", EcLevel::Q),
    ("H", EcLevel::H),
];
const SHAPES: [(&str, ModuleShape); 4] = [
    ("square", ModuleShape::Square),
    ("rounded", ModuleShape::RoundedSquare),
    ("circle", ModuleShape::Circle),
    ("diamond", ModuleShape::Diamond),
];
const PRINTS: [(&str, &str); 5] = [
    ("bash", "bash"),
    ("zsh", "zsh"),
    ("fish", "fish"),
    ("powershell", "powershell"),
    ("manual", "manual"),
];
const COLOURS: &[&str] = &["#000000", "#1d1d1f", "#3e429a"];

fn palettes() -> Vec<(&'static str, Palette)> {
    let named = |name| Palette::named(name).map(|palette| (name, palette));
    Palette::names().filter_map(named).collect()
}

fn names<T>(choices: &[(&'static str, T)]) -> Vec<&'static str> {
    choices.iter().map(|(name, _)| *name).collect()
}

/// The value called `name` in `choices`.
fn choose<T: Copy>(option: &str, name: &str, choices: &[(&str, T)]) -> Result<T, String> {
    let found = choices.iter().find(|(n, _)| *n == name);
    found.map(|(_, value)| *value).ok_or_else(|| {
        let names: Vec<&str> = choices.iter().map(|(n, _)| *n).collect();
        format!("{option} is one of {}, not \"{name}\"", names.join(", "))
    })
}

/// A number from `least` to `most`.
fn number<T>(option: &str, value: &str, (least, most): (T, T)) -> Result<T, String>
where
    T: core::str::FromStr + PartialOrd + core::fmt::Display,
{
    let found = value.parse().ok().filter(|n| (&least..=&most).contains(&n));
    found.ok_or_else(|| format!("{option} is {least} to {most}, not \"{value}\""))
}

/// `#rgb` or `#rrggbb`, with or without its sign.
fn colour(option: &str, value: &str) -> Result<Rgb, String> {
    let digits = value.strip_prefix('#').unwrap_or(value);
    let all: Option<Vec<u8>> = digits
        .chars()
        .map(|c| c.to_digit(16).map(|d| d as u8))
        .collect();
    match all.as_deref() {
        Some([r, g, b]) => Ok([r * 17, g * 17, b * 17]),
        Some([a, b, c, d, e, f]) => Ok([a * 16 + b, c * 16 + d, e * 16 + f]),
        _ => Err(format!(
            "{option} is a colour such as #1d1d1f, not \"{value}\""
        )),
    }
}

fn logo(name: &str) -> Result<Logo, String> {
    let mut bytes = Vec::new();
    let file = std::fs::File::open(name);
    // One byte more than a logo may have, so that it is refused and not cut.
    let read = file.and_then(|file| file.take((4 << 20) + 1).read_to_end(&mut bytes));
    read.map_err(|e| format!("cannot read the logo: {e}"))?;
    Logo::new(&bytes).map_err(|e| e.to_string())
}

pub const OPTIONS: [Opt; 18] = [
    Opt {
        name: "--format",
        value: Value::Of(|| names(&FORMATS)),
        what: "Default: terminal on a terminal, else svg",
        more: &[
            "What to write.",
            "Only an SVG or the format \\(lqterminal\\(rq goes to a terminal.",
            "PDF and EPS are for a printer: their edges are sharp at every size.",
        ],
        set: |o, v| choose("--format", v, &FORMATS).map(|f| o.format = Some(f)),
    },
    Opt {
        name: "--size",
        value: Value::Like("PIXELS", &["256", "512", "1024", "2048"]),
        what: "Width of an SVG or a PNG, default 512",
        more: &[
            "Width of an SVG or a PNG, with the light border that a scanner needs.",
            "Without it, 512.",
            "The most is 4096.",
            "A PNG needs at least two pixels for each small square; a smaller size is an error that names the right one.",
        ],
        set: |o, v| number("--size", v, (1, WIDEST)).map(|n| o.size = Some(n)),
    },
    Opt {
        name: "--width",
        value: Value::Like("MM", &["20", "30", "50", "100"]),
        what: "Width of a PDF or an EPS, default 50",
        more: &["Width of a PDF or an EPS in millimetres, 1 to 5000.", "Without it, 50."],
        set: |o, v| number("--width", v, (1.0, 5000.0)).map(|n| o.width = Some(n)),
    },
    Opt {
        name: "--level",
        value: Value::Of(|| names(&LEVELS)),
        what: "How much may be damaged, default M",
        more: &[
            "How much of the code may be damaged: about 7, 15, 25 or 30 percent.",
            "Without it, M.",
        ],
        set: |o, v| choose("--level", v, &LEVELS).map(|l| o.level = Some(l)),
    },
    Opt {
        name: "--strongest",
        value: Value::Nothing,
        what: "A higher level if the code stays as small",
        more: &["Take a higher level than that of \\-\\-level where the code stays as small."],
        set: |o, _| {
            o.wishes.strongest = true;
            Ok(())
        },
    },
    Opt {
        name: "--least-version",
        value: Value::Like("N", &["1", "2", "5", "10"]),
        what: "No smaller code than this, 1 to 40",
        more: &[
            "No smaller code than this version, 1 to 40, so that several codes have one size.",
            "Version 1 is 21 small squares wide, and each other one four more than the one before.",
        ],
        set: |o, v| number("--least-version", v, (1, 40)).map(|n| o.wishes.least_version = n),
    },
    Opt {
        name: "--micro",
        value: Value::Nothing,
        what: "A Micro QR code, for up to 35 digits",
        more: &[
            "A Micro QR code, with one large square, for up to 35 digits, 21 capitals or 15 other characters of ASCII.",
            "Not every reader knows it, so try yours.",
            "The smallest version is then 2 to 4, and there is no level H.",
        ],
        set: |o, _| {
            o.wishes.micro = true;
            Ok(())
        },
    },
    Opt {
        name: "--kanji",
        value: Value::Nothing,
        what: "Write Japanese in about half the room",
        more: &[
            "Write Japanese letters in the mode made for them, which takes about half the room.",
            "ZXing reads it; no phone was tried yet.",
        ],
        set: |o, _| {
            o.wishes.kanji = true;
            Ok(())
        },
    },
    Opt {
        name: "--shape",
        value: Value::Of(|| names(&SHAPES)),
        what: "The small squares",
        more: &[
            "The shape of the small squares.",
            "The three large ones stay solid, as scanners need them.",
        ],
        set: |o, v| choose("--shape", v, &SHAPES).map(|s| o.shape = Some(s)),
    },
    Opt {
        name: "--eyes",
        value: Value::Of(|| names(&Eyes::ALL)),
        what: "The three large squares",
        more: &["The three large squares."],
        set: |o, v| choose("--eyes", v, &Eyes::ALL).map(|e| o.design().eyes = e),
    },
    Opt {
        name: "--ink",
        value: Value::Like("COLOUR", COLOURS),
        what: "The dark colour, such as #1d1d1f",
        more: &[
            "The dark colour, as #rgb or #rrggbb.",
            "It has to be darker than the paper by 4.5 to 1, or a scanner may not read the code.",
        ],
        set: |o, v| {
            o.design();
            colour("--ink", v).map(|c| o.ink = Some(c))
        },
    },
    Opt {
        name: "--paper",
        value: Value::Like("COLOUR", &["none", "#ffffff", "#f3f3ff"]),
        what: "The light colour, or none to see through",
        more: &[
            "The light colour, as #rgb or #rrggbb, or \\(lqnone\\(rq for a clear ground.",
            "What lies behind a clear ground has to be light: the program cannot check that.",
        ],
        set: |o, v| {
            o.design();
            let paper = if v == "none" { Ok(None) } else { colour("--paper", v).map(Some) };
            paper.map(|p| o.paper = Some(p))
        },
    },
    Opt {
        name: "--palette",
        value: Value::Of(|| names(&palettes())),
        what: "Colours of Beonux or macOS",
        more: &[
            "The colours: black, beonux-dusk, beonux-porcelain, or an accent of Beonux or macOS such as beonux-coral or macos-blue.",
            "A wrong name lists them all.",
            "A colour that is too light for a scanner is made darker.",
            "\\-\\-ink and \\-\\-paper win over it.",
        ],
        set: |o, v| choose("--palette", v, &palettes()).map(|p| o.design().palette = p),
    },
    Opt {
        name: "--logo",
        value: Value::File,
        what: "A PNG or JPEG for the middle",
        more: &[
            "A PNG or a JPEG for the middle of the code, up to 4 MiB and 4096 pixels wide and high.",
            "The code gets a higher level or more squares until it can do without what the picture hides.",
            "Not together with \\-\\-outline or \\-\\-micro.",
        ],
        set: |o, v| logo(v).map(|l| o.design().logo = Some(l)),
    },
    Opt {
        name: "--outline",
        value: Value::Of(|| names(&Outline::ALL)),
        what: "The figure that the code becomes",
        more: &[
            "The figure that the code becomes.",
            "It has no light border of four modules, so a strict scanner may not read it.",
            "The code stands in it whole; the small squares around it mean nothing.",
            "The letter b is the code itself, with an empty hole.",
            "It holds 21 characters, or 30 in a web address without a path, at the level L.",
            "It is the mark of Beonux, and for Beonux only.",
        ],
        set: |o, v| choose("--outline", v, &Outline::ALL).map(|f| o.design().outline = f),
    },
    Opt {
        name: "--caption",
        value: Value::Like("WORDS", &[]),
        what: "A line below, such as \"Scan to play\"",
        more: &[
            "A line below the code, of up to 24 letters, digits and simple signs.",
            "Other programs can read it in the command line, so it is no place for a secret.",
        ],
        set: |o, v| {
            o.design().caption = v.to_string();
            Ok(())
        },
    },
    Opt {
        name: "--title",
        value: Value::Like("WORDS", &[]),
        what: "What a screen reader says",
        more: &[
            "What a screen reader says for an SVG or a PDF.",
            "Without it, the caption or \\(lqQR code\\(rq: never the text of the code.",
        ],
        set: |o, v| {
            o.design().title = v.to_string();
            Ok(())
        },
    },
    Opt {
        name: "--print",
        value: Value::Of(|| names(&PRINTS)),
        what: "Completions or the manual, and no code",
        more: &["Print the completions for a shell or this page, and read no text."],
        set: |o, v| choose("--print", v, &PRINTS).map(|s| o.print = Some(s)),
    },
];

/// Every argument, with `--name=value` taken apart.
fn words(args: &[String]) -> Vec<&str> {
    let mut words = Vec::new();
    for arg in args {
        match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => words.extend([name, value]),
            _ => words.push(arg.as_str()),
        }
    }
    words
}

pub fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut words = words(args).into_iter();
    while let Some(name) = words.next() {
        if !name.starts_with("--") {
            return Err("the text comes from standard input".to_string());
        }
        let known = OPTIONS.iter().find(|option| option.name == name);
        let option = known.ok_or_else(|| format!("unknown option \"{name}\""))?;
        let value = match option.value {
            Value::Nothing => "",
            _ => words.next().ok_or(format!("{name} needs a value"))?,
        };
        (option.set)(&mut options, value)?;
    }
    colours(&mut options);
    Ok(options)
}

/// Puts the two free colours over those of the palette.
fn colours(options: &mut Options) {
    let (ink, paper) = (options.ink, options.paper);
    let Some(design) = &mut options.design else {
        return;
    };
    if let Some(ink) = ink {
        (design.palette.ink, design.palette.eyes) = (ink, ink);
    }
    match paper {
        Some(Some(colour)) => design.palette.paper = colour,
        Some(None) => design.transparent = true,
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_has_three_or_six_digits() {
        assert_eq!(colour("--ink", "#1d1d1f"), Ok([0x1D, 0x1D, 0x1F]));
        assert_eq!(colour("--ink", "fA0"), Ok([0xFF, 0xAA, 0]));
        for wrong in ["", "#", "red", "#12345", "#1234567", "##123", "é12"] {
            assert!(colour("--ink", wrong).unwrap_err().contains("#1d1d1f"));
        }
    }

    #[test]
    fn the_free_colours_win_wherever_they_stand() {
        let parsed = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(ToString::to_string).collect();
            parse(&args).unwrap().design.unwrap()
        };
        let before = parsed(&["--ink=#123", "--paper=#fff", "--palette=beonux-dusk"]);
        let after = parsed(&["--palette=beonux-dusk", "--paper=#fff", "--ink=#123"]);
        assert_eq!(before, after);
        assert_eq!(
            (before.palette.eyes, before.palette.paper),
            ([17, 34, 51], [255; 3])
        );
        assert!(parsed(&["--paper", "none"]).transparent);
    }
}
