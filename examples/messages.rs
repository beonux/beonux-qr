// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What a phone opens by itself: a letter, a text message, a call, a place
//! and an event.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::payload::{message, Event};
use qrc::QRCode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let evening = Event::new("Opening night", "20270214T190000Z", "20270214T220000Z")
        .location("Main Street 1, Springfield")
        .to_ical()?;
    let place = message::place(51.5007, -0.1246).ok_or("no such place")?;
    for text in [
        message::email("shop@example.com", "Order 7", "Is it ready?"),
        message::sms("+44 1632 960000", "JOIN"),
        message::call("+44 1632 960000"),
        place,
        evening,
    ] {
        println!(
            "{text}\n{}",
            QRCode::from_string(text.clone()).to_terminal()
        );
    }
    Ok(())
}
