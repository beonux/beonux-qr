// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Payments in euro and accounts for an authenticator app.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::payload::otp::{OneTimePassword, OtpAlgorithm, OtpError};
use qrc::payload::sepa::SepaPayment;
use qrc::EcLevel;

const IBAN: &str = "DE71110220330123456789";

fn payment() -> SepaPayment {
    SepaPayment::new("Franz Mustermänn", IBAN)
}

fn wrong(payment: &SepaPayment) -> &'static str {
    let error = payment.to_text().unwrap_err();
    assert!(error.to_string().starts_with(error.field()));
    assert!(payment.to_code().is_err());
    error.field()
}

#[test]
fn a_payment_is_that_of_the_guideline() {
    // EPC069-12, version 3.0, 2.3: 95 characters in 96 bytes, version 6.
    let text = payment()
        .bic("BHBLDEHHXXX")
        .amount("12.3")
        .purpose("GDDS")
        .reference("RF18539007547034");
    let code = text.to_code().unwrap();
    let text = text.to_text().unwrap();
    assert_eq!(
        text,
        "BCD\n001\n1\nSCT\nBHBLDEHHXXX\nFranz Mustermänn\nDE71110220330123456789\nEUR12.3\nGDDS\nRF18539007547034"
    );
    assert_eq!((text.chars().count(), text.len()), (95, 96));
    assert_eq!(code.ec_level, EcLevel::M);
    assert!(code.to_qrcode().version() <= 6);
}

#[test]
fn a_payment_without_a_bank_leaves_its_line_empty() {
    let second = SepaPayment::new(
        "François D'Alsace S.A.",
        "FR14 2004 1010 0505 0001 3m02 606",
    )
    .amount("12.3")
    .text("Client:Marie Louise La Lune");
    assert_eq!(
        second.to_text().unwrap(),
        "BCD\n002\n1\nSCT\n\nFrançois D'Alsace S.A.\nFR1420041010050500013M02606\nEUR12.3\n\n\nClient:Marie Louise La Lune"
    );
    assert_eq!(
        payment().to_text().unwrap().lines().count(),
        7,
        "nothing follows the last field"
    );
    assert!(payment()
        .note("Thank you")
        .to_text()
        .unwrap()
        .ends_with("6789\n\n\n\n\nThank you"));
}

#[test]
fn one_wrong_digit_in_an_account_is_always_found() {
    for iban in [IBAN, "FR1420041010050500013M02606"] {
        for at in 2..iban.len() {
            for digit in ('0'..='9').filter(|d| iban.chars().nth(at) != Some(*d)) {
                let mut typed: Vec<char> = iban.chars().collect();
                typed[at] = digit;
                let typed: String = typed.into_iter().collect();
                assert_eq!(wrong(&SepaPayment::new("A", &typed)), "iban", "{typed}");
            }
        }
    }
    for typed in [
        "",
        "DE",
        "7111",
        "DE71",
        "ÄE71110220330123456789",
        "DE7111022033012345678-",
        &"DE71".repeat(9),
    ] {
        assert_eq!(wrong(&SepaPayment::new("A", typed)), "iban");
    }
    // 97 more or less: the rest of a division is the same, and the number is not.
    assert_eq!(
        wrong(&SepaPayment::new("A", "GB00WEST12345698765432")),
        "iban"
    );
}

fn all_wrong(field: &str, payments: impl IntoIterator<Item = SepaPayment>) {
    for payment in payments {
        assert_eq!(wrong(&payment), field, "{payment:?}");
    }
}

#[test]
fn a_payment_refuses_what_is_no_bank_amount_or_purpose() {
    let named = |name: &str| SepaPayment::new(name, IBAN);
    all_wrong("name", [named(""), named("A\nB"), named(&"ü".repeat(71))]);
    let banks = ["BHBL", "BHBL1EHH", "BHBLDEHH\n", "BHBLDEHHXXÄ"];
    all_wrong("bic", banks.map(|bic| payment().bic(bic)));
    let amounts = [
        "0",
        "0.00",
        ".5",
        "5.",
        "1,5",
        "-1",
        "1.234",
        "1000000000",
        "1e3",
        "1\n",
    ];
    all_wrong("amount", amounts.map(|amount| payment().amount(amount)));
    all_wrong(
        "purpose",
        ["GDDSX", "G-", "\n"].map(|code| payment().purpose(code)),
    );
}

#[test]
fn a_line_that_reaches_into_the_next_is_refused() {
    let long = |length: usize| "ü".repeat(length);
    let references = ["RF19539007547034", "RF18 5390", "a\rb", &long(36)];
    all_wrong(
        "reference",
        references.map(|text| payment().reference(text)),
    );
    let both = payment().text("a").reference("b");
    all_wrong(
        "text",
        [payment().text(long(141)), payment().text("a\nb"), both],
    );
    all_wrong("note", [payment().note(long(71)), payment().note("\u{7}")]);
    all_wrong("payment", [payment().text("€".repeat(100))]);
}

#[test]
fn every_field_takes_what_it_may_hold() {
    for amount in ["0.01", "1", "12.3", "999999999.99"] {
        assert!(payment()
            .amount(amount)
            .to_text()
            .unwrap()
            .ends_with(amount));
    }
    for reference in ["RF18539007547034", "RF", "RFID", "2027/17", "é"] {
        assert!(payment().reference(reference).to_text().is_ok());
    }
    let full = SepaPayment::new("n".repeat(70), IBAN)
        .bic("BHBLDEHH")
        .amount("999999999.99")
        .purpose("GDDS")
        .text("t".repeat(140));
    assert!(full.to_code().unwrap().to_qrcode().version() <= 13);
}

#[test]
fn a_code_for_a_payment_is_never_larger_than_the_guideline_allows() {
    // An account of letters saves no room, so that the last bytes do not fit.
    let accounts = (2..99).map(|check| format!("XX{check:02}ABCDEFGHIJK"));
    let iban = accounts
        .into_iter()
        .find(|iban| SepaPayment::new("A", iban).to_text().is_ok());
    let of = |bytes: usize| {
        let text = "é".repeat(bytes.min(280) / 2);
        let note = "n".repeat(bytes - text.len());
        SepaPayment::new("A", iban.as_ref().unwrap())
            .text(text)
            .note(note)
    };
    let mut refused = Vec::new();
    for bytes in 250..330 {
        let length = of(bytes).to_text().map(|text| text.len());
        match of(bytes).to_code() {
            Ok(code) => assert!(code.to_qrcode().version() <= 13),
            Err(error) => refused.push((error.field(), length.is_ok())),
        }
    }
    assert!(
        refused.contains(&("payment", true)),
        "331 bytes, and a version too large"
    );
    assert!(refused.contains(&("payment", false)), "more than 331 bytes");
}

fn account() -> OneTimePassword {
    OneTimePassword::new(
        "ACME Co",
        "john.doe@email.com",
        "hxdm vjec jjws rb3h wizr 4ifu gftm xboz",
    )
}

#[test]
fn an_account_is_the_address_that_apps_know() {
    let start = "otpauth://totp/ACME%20Co:john.doe%40email.com?secret=HXDMVJECJJWSRB3HWIZR4IFUGFTMXBOZ&issuer=ACME%20Co";
    assert_eq!(account().to_uri().unwrap(), start);
    let all = account()
        .algorithm(OtpAlgorithm::Sha256)
        .digits(8)
        .period(60);
    assert_eq!(
        all.to_uri().unwrap(),
        format!("{start}&algorithm=SHA256&digits=8&period=60")
    );
    let counted = account()
        .counter(7)
        .algorithm(OtpAlgorithm::Sha512)
        .to_uri()
        .unwrap();
    assert_eq!(
        counted,
        format!(
            "{}&algorithm=SHA512&counter=7",
            start.replace("totp", "hotp")
        )
    );
    let padded = OneTimePassword::new("A", "b", "MZXW6===").to_uri().unwrap();
    assert!(padded.contains("secret=MZXW6&"));
}

#[test]
fn an_account_that_no_app_could_use_is_refused_without_its_secret() {
    let of = |issuer, name, secret| OneTimePassword::new(issuer, name, secret);
    let good = "JBSWY3DPEHPK3PXP";
    for (account, error) in [
        (of("", "a", good), OtpError::Name),
        (of("A:B", "a", good), OtpError::Name),
        (of("A", " ", good), OtpError::Name),
        (of("A", "a", ""), OtpError::Secret),
        (of("A", "a", "JBSWY3DPEHPK3PX1"), OtpError::Secret),
        (of("A", "a", "JBSWY3DPE"), OtpError::Secret),
        (account().digits(7), OtpError::Digits),
        (account().period(0), OtpError::Period),
    ] {
        assert_eq!(account.to_uri(), Err(error));
        assert!(!error.to_string().is_empty());
        assert!(!format!("{error:?} {error} {account:?}").contains("JBSW"));
    }
    assert!(!format!("{:?}", account()).contains("HXDM"));
}
