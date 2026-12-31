// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Products, messages, places and events as text for a phone.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::payload::link::LinkError;
use qrc::payload::{message, Event, ProductLink};

const SHOP: &str = "https://id.example.com";
const NUMBER: &str = "9506000134352";

#[test]
fn a_product_link_has_its_keys_in_the_order_of_the_standard() {
    let link = ProductLink::new(format!("{SHOP}/"), NUMBER)
        .serial("7/8")
        .batch("A B".replace(' ', "-"))
        .expires("271200");
    assert_eq!(
        link.to_link().unwrap(),
        "https://id.example.com/01/09506000134352/10/A-B/21/7%2F8?17=271200"
    );
    let bare = ProductLink::new("http://example.com/x", "96385074");
    assert_eq!(
        bare.to_link().unwrap(),
        "http://example.com/x/01/00000096385074"
    );
}

#[test]
fn every_mistyped_digit_of_a_product_number_is_found() {
    for place in 0..NUMBER.len() {
        for digit in '0'..='9' {
            let mut number: Vec<char> = NUMBER.chars().collect();
            let same = number[place] == digit;
            number[place] = digit;
            let number: String = number.into_iter().collect();
            let link = ProductLink::new(SHOP, number).to_link();
            assert_eq!(link.is_ok(), same);
            assert!(same || link == Err(LinkError::CheckDigit));
        }
    }
}

#[test]
fn each_wrong_part_of_a_product_link_is_named() {
    let link = || ProductLink::new(SHOP, NUMBER);
    let cases = [
        (
            ProductLink::new("ftp://example.com", NUMBER),
            LinkError::Address,
            "https://",
        ),
        (
            ProductLink::new("https:///x", NUMBER),
            LinkError::Address,
            "https://",
        ),
        (
            ProductLink::new("https://a.example?b", NUMBER),
            LinkError::Address,
            "?",
        ),
        (
            ProductLink::new(SHOP, "123"),
            LinkError::Number,
            "8, 12, 13 or 14",
        ),
        (
            ProductLink::new(SHOP, "95060001343x2"),
            LinkError::Number,
            "digits",
        ),
        (
            ProductLink::new(SHOP, "9506000134353"),
            LinkError::CheckDigit,
            "last digit",
        ),
        (link().batch(""), LinkError::Batch, "batch"),
        (link().serial("x".repeat(21)), LinkError::Serial, "serial"),
        (link().expires("271331"), LinkError::Day, "YYMMDD"),
        (link().expires("271232"), LinkError::Day, "YYMMDD"),
        (link().expires("2712"), LinkError::Day, "YYMMDD"),
        (link().expires("27é12"), LinkError::Day, "YYMMDD"),
    ];
    for (link, error, words) in cases {
        assert_eq!(link.to_link(), Err(error), "{link:?}");
        assert!(error.to_string().contains(words), "{error}");
    }
}

#[test]
fn a_letter_cannot_get_a_field_that_nobody_wrote() {
    let letter = message::email("a@example.com?bcc=b@example.com", "x&cc=c@example.com", "");
    assert_eq!(
        letter,
        "mailto:a@example.com%3Fbcc%3Db@example.com?subject=x%26cc%3Dc%40example.com"
    );
    assert_eq!(
        message::email("a@example.com", "", ""),
        "mailto:a@example.com"
    );
}

#[test]
fn a_telephone_number_keeps_its_plus_and_its_digits_only() {
    assert_eq!(message::call(" +44 (0)1632-960000"), "tel:+4401632960000");
    assert_eq!(message::sms("01632 960000", "a:b"), "SMSTO:01632960000:a:b");
}

#[test]
fn a_place_that_is_not_on_earth_has_no_code() {
    assert_eq!(
        message::place(-90.0, 180.0).unwrap(),
        "geo:-90.000000,180.000000"
    );
    for (latitude, longitude) in [(90.1, 0.0), (0.0, -180.1), (f64::NAN, 0.0)] {
        assert_eq!(message::place(latitude, longitude), None);
    }
}

#[test]
fn an_event_keeps_its_commas_and_lines_in_one_field() {
    let event = Event::new(
        "Food, wine\nand END:VEVENT",
        "20270214T190000",
        "20270214T190000",
    );
    let text = event.location("A; B").to_ical().unwrap();
    assert!(text.contains("\r\nSUMMARY:Food\\, wine\\nand END:VEVENT\r\n"));
    assert!(text.contains("\r\nLOCATION:A\\; B\r\nDTSTART:20270214T190000\r\n"));
    assert_eq!(text.lines().filter(|l| *l == "END:VEVENT").count(), 1);
}

#[test]
fn an_event_with_an_impossible_time_is_refused() {
    let good = "20270214T190000Z";
    for (start, end) in [
        (good, "20270214T185959Z"),
        (good, "20270214T200000"),
        ("2027-02-14T19:00", good),
        ("20271314T190000Z", good),
        ("20270200T190000Z", good),
        ("20270214T240000Z", good),
        ("20270214T196000Z", good),
        ("20270214T190060Z", good),
        ("20270214 190000Z", good),
    ] {
        let error = Event::new("x", start, end).to_ical().unwrap_err();
        assert!(error.to_string().contains("YYYYMMDDTHHMMSS"), "{start}");
    }
}
