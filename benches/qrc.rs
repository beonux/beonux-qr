// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! How long each step takes: `cargo bench`, or `cargo bench -- svg` for the
//! lines that hold a word. Without a benchmark crate: the median of many
//! short rounds is enough to compare two versions on one machine.
//!
//! Each line has a limit, about four times what an Apple M1 Pro took on
//! 2027-01-01. A shared runner stays below it; a step that has become four
//! times slower does not, and the run fails.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use image::{ImageBuffer, Rgba};
use qrc::design::{Design, Logo, Outline, Palette};
use qrc::payload::{
    BusinessCard, Event, MeCard, MerchantAccount, MerchantPayment, OneTimePassword, ProductLink,
    SepaPayment, WifiNetwork,
};
use qrc::{BlendOptions, EcLevel, ModuleShape, QRCode, QrCode, Wishes};
use std::hint::black_box;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const ROUNDS: usize = 31;
const ROUND: Duration = Duration::from_millis(8);

/// Whether a step was over its limit.
static SLOW: AtomicBool = AtomicBool::new(false);

/// Runs `work` for about a quarter of a second and prints the median time.
/// `most` is its limit in microseconds.
fn time<T>(name: &str, most: f64, mut work: impl FnMut() -> T) {
    let wanted = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    if wanted.is_some_and(|w| !name.contains(&w)) {
        return;
    }
    let mut rounds: Vec<f64> = (0..ROUNDS)
        .map(|_| {
            let start = Instant::now();
            let mut runs = 0u32;
            while start.elapsed() < ROUND {
                black_box(work());
                runs += 1;
            }
            start.elapsed().as_secs_f64() * 1e6 / f64::from(runs)
        })
        .collect();
    rounds.sort_by(f64::total_cmp);
    let (low, high) = (rounds[ROUNDS / 10], rounds[ROUNDS - 1 - ROUNDS / 10]);
    println!(
        "{name:<28} {:>10.1} us   ({low:.1} to {high:.1})",
        rounds[ROUNDS / 2]
    );
    if rounds[ROUNDS / 2] > most {
        println!("{name:<28} is over its limit of {most} us");
        SLOW.store(true, Ordering::Relaxed);
    }
}

fn encoding() {
    for (name, length, most) in [
        ("encode 20 bytes", 20, 110.0),
        ("encode 300", 300, 430.0),
        ("encode 2900", 2900, 3_800.0),
    ] {
        let data = vec![b'a'; length];
        time(name, most, || QrCode::new(black_box(&data), EcLevel::L));
    }
    let digits = vec![b'7'; 7000];
    time("encode 7000 digits", 6_300.0, || {
        QrCode::new(black_box(&digits), EcLevel::L)
    });
    let wish = |micro, kanji| Wishes {
        micro,
        kanji,
        ..Wishes::default()
    };
    let (micro, kanji) = (wish(true, false), wish(false, true));
    time("encode Micro QR", 24.0, || {
        QrCode::with(black_box(b"PART 7"), EcLevel::L, &micro)
    });
    let japanese = "東京都千代田区".repeat(8);
    time("encode Kanji", 190.0, || {
        QrCode::with(black_box(japanese.as_bytes()), EcLevel::L, &kanji)
    });
    let long = vec![b'a'; 1000];
    time("split into several", 6_100.0, || {
        QrCode::split(black_box(&long), EcLevel::M, 10)
    });
}

/// The reader is only built for tests and fuzzing: `make bench` asks for it.
#[cfg(fuzzing)]
fn reading() {
    for (name, length, most) in [("read 20 bytes", 20, 26.0), ("read 2900", 2900, 1_900.0)] {
        let code = QrCode::new(&vec![b'a'; length], EcLevel::L).unwrap();
        time(name, most, || qrc::read(black_box(&code)));
    }
}

fn drawing(qr: &QRCode) {
    let circles = qr.clone().with_shape(ModuleShape::Circle);
    time("terminal", 210.0, || qr.to_terminal());
    time("modules, checked", 150.0, || qr.try_to_qrcode());
    time("modules", 150.0, || qr.to_qrcode());
    time("svg squares", 290.0, || qr.to_svg(512));
    time("svg circles", 430.0, || circles.to_svg(512));
}

/// Pictures of pixels.
fn pictures(qr: &QRCode) {
    let circles = qr.clone().with_shape(ModuleShape::Circle);
    time("picture 512", 3_000.0, || qr.to_image(512));
    time("picture 512 circles", 4_900.0, || circles.to_image(512));
    time("picture as to_png", 2_700.0, || qr.to_png(512));
    time("picture 300 x 200", 770.0, || qr.resized(300, 200));
    time("colorize", 170.0, || qr.colorized(Rgba([200, 0, 0, 255])));
}

/// Files of pixels.
fn files(qr: &QRCode) {
    time("jpg 512, best quality", 18_000.0, || {
        qr.to_jpg_with_quality(512, 100)
    });
    time("png 512", 8_200.0, || qr.to_png_bytes(512));
    time("jpg 512", 19_000.0, || qr.to_jpg(512));
    time("gif 512", 20_000.0, || qr.to_gif(512));
}

fn composing(qr: &QRCode) {
    let logo = ImageBuffer::from_pixel(60, 60, Rgba([200, 0, 0, 255]));
    time("overlay a logo", 2_300.0, || qr.overlaid_with(&logo));
    time("control image 768", 13_000.0, || qr.to_control_image(768));
    let several = vec![qr.clone(); 4];
    time("combine 4", 17_000.0, || QRCode::combined(&several));
    time("blend", 28_000.0, || {
        qr.blended_with(&logo, &BlendOptions::default())
    });
}

/// The figures and the b.
fn figures() {
    let designs = Outline::ALL.map(|(name, outline)| {
        let design = Design {
            outline,
            ..Design::default()
        };
        (name, design)
    });
    let short = QRCode::from_string("https://qrclib.com".to_string());
    for (name, design) in &designs {
        // The b looks for bits that leave its hole empty.
        let most = if *name == "beonux" { 44_000.0 } else { 1_200.0 };
        time(&format!("design {name}"), most, || short.designed(design));
    }
}

/// A logo, and the files for a printer.
fn designing(qr: &QRCode) {
    let file = qr.to_png_bytes(256).unwrap();
    time("read a logo", 770.0, || Logo::new(black_box(&file)));
    let logo = Design {
        logo: Some(Logo::new(&file).unwrap()),
        ..Design::default()
    };
    time("design with a logo", 420.0, || qr.designed(&logo));
    time("find a palette", 4.0, || {
        Palette::named(black_box("macos-gray"))
    });

    let art = qr.designed(&Design::default()).unwrap();
    time("design to svg", 970.0, || art.to_svg(512));
    time("design to picture 512", 13_000.0, || art.to_image(512));
    time("design to png 512", 20_000.0, || art.to_png_bytes(512));
    time("design to pdf", 12_000.0, || art.to_pdf(30.0));
    time("design to eps", 970.0, || art.to_eps(30.0));
}

/// The texts that phones act on.
fn payloads() {
    let card = BusinessCard::new("Ada Example").phone("+441632960000");
    time("vcard", 2.0, || card.to_vcard());
    let card = MeCard::new("Ada Example").phone("+441632960000");
    time("mecard", 2.0, || card.to_mecard());
    let network = WifiNetwork::new("Cafe; upstairs").password("correct horse");
    time("wifi", 2.0, || network.to_qr_string());
    let event = Event::new("Opening night", "20270214T190000Z", "20270214T220000Z");
    time("event", 2.0, || event.to_ical());
    let link = ProductLink::new("https://id.example.com", "9506000134352").batch("ABC123");
    time("product link", 2.0, || link.to_link());
    let text = "one text that comes again and again ".repeat(20);
    time("compress 720 bytes", 33.0, || {
        QRCode::compressed(black_box(&text))
    });
}

/// The texts for money and for accounts.
fn payments() {
    let account = MerchantAccount::new(26, "com.example.pay").merchant_id("12345678");
    let payment = MerchantPayment::new(account, "840", "US", "Acme Coffee", "Springfield");
    time("emvco", 7.0, || payment.to_emvco());
    let transfer = SepaPayment::new("Example Shop", "DE89370400440532013000").amount("12.30");
    time("sepa", 2.0, || transfer.to_text());
    time("sepa code", 140.0, || transfer.to_code());
    let password = OneTimePassword::new("Example", "ada", "JBSWY3DPEHPK3PXP");
    time("one-time password", 2.0, || password.to_uri());
}

fn main() -> ExitCode {
    let text = "https://qrclib.com/a/page?with=words";
    let qr = QRCode::from_string(text.to_string()).with_ec_level(EcLevel::H);
    encoding();
    #[cfg(fuzzing)]
    reading();
    drawing(&qr);
    pictures(&qr);
    files(&qr);
    composing(&qr);
    figures();
    designing(&qr);
    payloads();
    payments();
    ExitCode::from(u8::from(SLOW.load(Ordering::Relaxed)))
}
