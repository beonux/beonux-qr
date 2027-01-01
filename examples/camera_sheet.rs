// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A page with numbered codes, to scan with a phone from a screen and from
//! paper. Tick what happened; the line at the end goes into docs/CAMERAS.md.
//!
//! `cargo run --example camera_sheet > sheet.html`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::design::{Design, Logo, Outline, Palette};
use qrc::payload::{
    message, BusinessCard, Event, OneTimePassword, SepaPayment, WifiNetwork, WifiSecurity,
};
use qrc::{EcLevel, ModuleShape, QRCode, QrCode, Wishes};
use std::error::Error;
use std::fmt::Write as _;

const ADDRESS: &str = "https://beonux.com";

/// A code on the sheet: what it is, what a scan should do, how wide it is in
/// millimetres, and its picture.
struct Entry {
    what: String,
    does: &'static str,
    wide: u32,
    svg: String,
}

fn drawn(code: &QRCode, design: &Design) -> Result<String, Box<dyn Error>> {
    Ok(code.designed(design)?.to_svg(600))
}

/// The address with the number of the entry behind it: an iPhone shows no link
/// for an address that it has just shown, so that no two may be the same.
fn address(number: usize) -> QRCode {
    QRCode::from_string(format!("{ADDRESS}/?{number}"))
}

/// The same address, at three sizes, in every shape and with a logo.
fn plain() -> Result<Vec<Entry>, Box<dyn Error>> {
    let mut all = Vec::new();
    for wide in [10, 15, 20] {
        let svg = drawn(&address(all.len() + 1), &Design::default())?;
        let what = format!("Squares, {wide} mm");
        all.push((what, wide, svg));
    }
    for (name, shape) in [
        ("Rounded", ModuleShape::RoundedSquare),
        ("Circles", ModuleShape::Circle),
        ("Diamonds", ModuleShape::Diamond),
    ] {
        let design = Design {
            modules: Some(shape),
            ..Design::default()
        };
        all.push((
            name.to_string(),
            20,
            drawn(&address(all.len() + 1), &design)?,
        ));
    }
    let blue = image::RgbaImage::from_pixel(64, 64, image::Rgba([0, 82, 204, 255]));
    let mut file = std::io::Cursor::new(Vec::new());
    blue.write_to(&mut file, image::ImageFormat::Png)?;
    let logo = Design {
        logo: Some(Logo::new(file.get_ref())?),
        ..Design::default()
    };
    all.push((
        "With a logo".to_string(),
        25,
        drawn(&address(all.len() + 1), &logo)?,
    ));
    let colour = Design {
        palette: Palette::of([0, 82, 204]),
        ..Design::default()
    };
    all.push((
        "Blue on white".to_string(),
        20,
        drawn(&address(all.len() + 1), &colour)?,
    ));
    let entry = |(what, wide, svg)| Entry {
        what,
        does: "Opens beonux.com",
        wide,
        svg,
    };
    Ok(all.into_iter().map(entry).collect())
}

/// The figures. `before` entries stand above them.
fn figures(before: usize) -> Result<Vec<Entry>, Box<dyn Error>> {
    let figures = Outline::ALL.iter().filter(|(name, _)| *name != "none");
    let entry = |(at, (name, outline)): (usize, &(&str, Outline))| {
        let design = Design {
            outline: *outline,
            ..Design::default()
        };
        Ok(Entry {
            what: format!("Figure: {name}"),
            does: "Opens beonux.com",
            wide: 45,
            svg: drawn(&address(before + at + 1), &design)?,
        })
    };
    figures.enumerate().map(entry).collect()
}

fn payloads() -> Result<Vec<Entry>, Box<dyn Error>> {
    let card = BusinessCard::new("Ada Example").phone("+441632960000");
    let network = WifiNetwork::new("Example; upstairs").security(WifiSecurity::Wpa);
    let event = Event::new("Example event", "20270601T180000", "20270601T190000");
    let transfer = SepaPayment::new("Franz Mustermänn", "DE71110220330123456789").amount("12.30");
    let account = OneTimePassword::new("Example", "alice", "JBSWY3DPEHPK3PXP");
    let texts = [
        ("Contact", "Offers to save Ada Example", card.to_vcard()),
        (
            "Wi-Fi",
            "Offers to join \"Example; upstairs\", which does not exist",
            network.password("correct horse").to_qr_string(),
        ),
        ("Event", "Offers an event on 1 June 2027", event.to_ical()?),
        (
            "Text message",
            "Offers a message with JOIN",
            message::sms("+441632960000", "JOIN"),
        ),
        ("Call", "Offers a call", message::call("+441632960000")),
        (
            "Letter",
            "Offers a letter with the subject Hello",
            message::email("somebody@example.com", "Hello", "A test"),
        ),
        (
            "Place",
            "Shows a place in London",
            message::place(51.5007, -0.1246).ok_or("a place on earth")?,
        ),
        (
            "SEPA transfer",
            "A banking app fills in 12.30 euro; do not send it",
            transfer.to_text()?,
        ),
        (
            "One-time password",
            "An authenticator app adds Example; delete it afterwards",
            account.to_uri()?,
        ),
    ];
    let entry = |(what, does, text): (&str, _, _)| {
        Ok(Entry {
            what: what.to_string(),
            does,
            wide: 30,
            svg: drawn(&QRCode::from_string(text), &Design::default())?,
        })
    };
    texts.map(entry).into_iter().collect()
}

/// What phones may not know: Micro QR, Kanji, and a text in two codes.
fn rare() -> Result<Vec<Entry>, Box<dyn Error>> {
    let wished = |text: &str, wishes| {
        let code = QRCode::from_string(text.to_string()).with_ec_level(EcLevel::L);
        drawn(&code.with_wishes(wishes), &Design::default())
    };
    let micro = Wishes {
        micro: true,
        ..Wishes::default()
    };
    let kanji = Wishes {
        kanji: true,
        ..Wishes::default()
    };
    let mut all = vec![
        ("Micro QR", "Shows PART 7", wished("PART 7", micro)?),
        ("Kanji", "Shows 東京都", wished("東京都", kanji)?),
    ];
    let parts = QrCode::split(
        "One text in two codes. ".repeat(4).as_bytes(),
        EcLevel::M,
        4,
    )?;
    for code in &parts {
        all.push((
            "One of several",
            "Shows a part, or asks for the rest",
            squares(code),
        ));
    }
    let entry = |(what, does, svg): (&str, _, _)| Entry {
        what: what.to_string(),
        does,
        wide: 25,
        svg,
    };
    Ok(all.into_iter().map(entry).collect())
}

/// A code drawn square by square, with its border.
fn squares(code: &QrCode) -> String {
    let side = code.width() + 8;
    let mut path = String::new();
    for y in 0..code.width() {
        for x in (0..code.width()).filter(|x| code[(*x, y)] == qrc::Color::Dark) {
            let _ = write!(path, "M{} {}h1v1h-1z", x + 4, y + 4);
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {side} {side}\" role=\"img\">\
         <title>QR code</title><path fill=\"#fff\" d=\"M0 0h{side}v{side}H0z\"/><path d=\"{path}\"/></svg>"
    )
}

const HEAD: &str = r#"<!DOCTYPE html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Codes for a phone</title>
<style>
body { font: 16px/1.5 system-ui, sans-serif; margin: 2rem auto; max-width: 64rem; padding: 0 1rem; color: #1d1d1f; background: #fff }
ol { display: grid; grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr)); gap: 2.5rem 1.5rem; padding: 0; list-style: none }
li { break-inside: avoid }
svg { display: block; width: 100%; height: auto }
figure { margin: 0 0 .75rem }
p { margin: 0 }
label { display: inline-block; padding: .6rem .8rem .6rem 0 }
output { display: block; padding: 1rem; background: #f2f2f4; overflow-wrap: anywhere; user-select: all }
@page { size: A4; margin: 15mm }
@media print { label, .screen { display: none } body { margin: 0; padding: 0 } ol { grid-template-columns: 1fr 1fr; gap: 25mm 20mm } }
</style>
<h1>Codes for a phone</h1>
<p>Open the camera of the phone, point it at one code after the other, and tick what happened. Stop where you like.</p>
<ol>
"#;

const FOOT: &str = r#"</ol>
<div class="screen">
<h2>The result</h2>
<output id="result">Nothing is ticked yet.</output>
</div>
<script>
document.addEventListener("change", () => {
  const ticked = [...document.querySelectorAll("input:checked")];
  document.getElementById("result").textContent = ticked.map((i) => i.name + " " + i.value).join(", ");
});
</script>
</html>
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let plain = plain()?;
    let figures = figures(plain.len())?;
    let all = [plain, figures, payloads()?, rare()?];
    let mut page = HEAD.to_string();
    for (at, entry) in all.into_iter().flatten().enumerate() {
        let (
            number,
            Entry {
                what,
                does,
                wide,
                svg,
            },
        ) = (at + 1, entry);
        writeln!(
            page,
            "<li><figure style=\"width:{wide}mm\">{svg}</figure><p><b>{number}. {what}</b><p>{does}<p>\
             <label><input type=\"radio\" name=\"{number}\" value=\"yes\"> Yes</label>\
             <label><input type=\"radio\" name=\"{number}\" value=\"no\"> No</label></li>"
        )?;
    }
    print!("{page}{FOOT}");
    Ok(())
}
