// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Structured payload builders: Wi-Fi, MeCard and EMVCo merchant payments.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::payload::emvco::{MerchantAccount, MerchantPayment};
use qrc::payload::mecard::MeCard;
use qrc::payload::wifi::{WifiNetwork, WifiSecurity};
use qrc::QRCode;

/// Asserts that `payload` encodes to a valid QR code (correct version selected,
/// no panic) — i.e. the builder output is within QR capacity and encodable.
fn encodes(payload: &str) {
    assert!(QRCode::from_string(payload.to_string())
        .try_to_qrcode()
        .is_ok());
}

// --- Wi-Fi -----------------------------------------------------------------

#[test]
fn a_hidden_wifi_with_a_password_is_escaped() {
    let wifi = WifiNetwork::new("Cafe; Guest")
        .security(WifiSecurity::Wpa)
        .password("p:a,s\"s\\word")
        .hidden(true);
    let s = wifi.to_qr_string();
    assert_eq!(
        s,
        "WIFI:T:WPA;S:Cafe\\; Guest;P:p\\:a\\,s\\\"s\\\\word;H:true;;"
    );
    assert_eq!(wifi.to_string(), s);
    encodes(&s);
}

#[test]
fn an_open_wifi_leaves_the_password_out() {
    // An open network drops the key even if one was set.
    let s = WifiNetwork::new("Free WiFi")
        .security(WifiSecurity::None)
        .password("ignored")
        .to_qr_string();
    assert_eq!(s, "WIFI:T:nopass;S:Free WiFi;;");
}

#[test]
fn a_wifi_names_only_what_was_set() {
    let s = WifiNetwork::new("Old")
        .security(WifiSecurity::Wep)
        .to_qr_string();
    assert_eq!(s, "WIFI:T:WEP;S:Old;;");
    assert_eq!(WifiSecurity::default(), WifiSecurity::Wpa);
    assert_eq!(WifiNetwork::default(), WifiNetwork::new(""));
}

// --- MeCard ----------------------------------------------------------------

#[test]
fn a_mecard_escapes_and_names_only_what_was_set() {
    let card = MeCard::new("Doe,Jane")
        .reading("doe,jane")
        .phone("+15550100")
        .email("jane@acme.example")
        .url("https://acme.example")
        .address("1 Market St")
        .birthday("19900101")
        .note("hi; there");
    let s = card.to_mecard();
    assert!(s.starts_with("MECARD:N:Doe\\,Jane;"));
    assert!(s.contains("TEL:+15550100;"));
    assert!(s.contains("SOUND:doe\\,jane;"));
    assert!(s.contains("NOTE:hi\\; there;"));
    assert!(s.ends_with(";;"));
    assert_eq!(card.to_string(), s);
    encodes(&s);

    let minimal = MeCard::new("Solo").to_mecard();
    assert_eq!(minimal, "MECARD:N:Solo;;");
    assert_eq!(MeCard::default(), MeCard::new(""));
}

// --- EMVCo -----------------------------------------------------------------

#[test]
fn a_payment_with_an_amount_has_a_right_check_sum() {
    let account = MerchantAccount::new(26, "com.example.pay").merchant_id("12345678");
    let payment = MerchantPayment::new(account, "840", "US", "Acme Coffee", "Springfield")
        .category_code("5814")
        .amount("4.50");
    let s = payment.to_emvco().unwrap();

    assert!(s.starts_with("000201")); // payload format indicator
    assert!(s.contains("010212")); // dynamic point-of-initiation
    assert!(s.contains("5303840")); // currency 840
    assert!(s.contains("54044.50")); // amount
    assert!(s.contains("5802US")); // country
    encodes(&s);

    // The trailing 4 hex chars are a correct CRC over the rest + "6304".
    let (body, crc) = s.split_at(s.len() - 4);
    let mut c: u16 = 0xFFFF;
    for &b in body.as_bytes() {
        c ^= u16::from(b) << 8;
        for _ in 0..8 {
            c = if c & 0x8000 != 0 {
                (c << 1) ^ 0x1021
            } else {
                c << 1
            };
        }
    }
    assert_eq!(crc, format!("{c:04X}"));
}

#[test]
fn a_payment_without_an_amount_is_static_and_tags_stay_in_range() {
    // No amount -> static (point of initiation 11), no tag 54.
    let account = MerchantAccount::new(10, "com.example"); // tag clamped up to 26
    let s = MerchantPayment::new(account, "978", "FR", "Boulangerie", "Paris")
        .to_emvco()
        .unwrap();
    assert!(s.contains("010211")); // static
    assert!(!s.contains("5404"));
    assert!(s.contains("26150011com.example")); // tag 26, len 15, inner 00||11||com.example

    // Tag above range clamps down to 51.
    let high = MerchantAccount::new(99, "g");
    let s = MerchantPayment::new(high, "840", "US", "M", "C")
        .to_emvco()
        .unwrap();
    assert!(s.contains("51050001g")); // clamped tag 51, inner = 00||01||g
}

/// The fields of a payment as a reader finds them: two digits of tag, two of
/// length, the value.
fn fields(mut text: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    while !text.is_empty() {
        let (length, rest) = (text[2..4].parse().unwrap(), &text[4..]);
        found.push((&text[..2], &rest[..length]));
        text = &rest[length..];
    }
    found
}

/// A payment with one field changed; the others are right.
fn payment_with(field: &str, value: &str) -> MerchantPayment {
    let or = |name: &str, usual: &str| if field == name { value } else { usual }.to_string();
    let account = MerchantAccount::new(26, or("account identifier", "com.example"))
        .merchant_id(or("merchant id", "1"));
    MerchantPayment::new(
        account,
        or("currency", "840"),
        or("country code", "US"),
        or("merchant name", "Shop"),
        or("merchant city", "City"),
    )
    .category_code(or("category code", "0000"))
    .amount(or("amount", "1.50"))
}

/// The longest value each field takes, and where a reader finds it.
const LONGEST: [(&str, &str, &str); 8] = [
    ("category code", "52", "5814"),
    ("currency", "53", "978"),
    ("amount", "54", "1234567890.12"),
    ("country code", "58", "FR"),
    ("merchant name", "59", "A name of 25 characters !"),
    ("merchant city", "60", "Fifteen letters"),
    (
        "account identifier",
        "00",
        "an.identifier.of.32.characters.x",
    ),
    (
        "merchant id",
        "01",
        "with an identifier of 11 characters, an id may have 80 of them, just as this one",
    ),
];

#[test]
fn a_payment_field_is_read_back_as_it_was_given() {
    for (field, tag, value) in LONGEST {
        let text = payment_with(field, value).to_emvco().unwrap();
        let outer = fields(&text);
        let account = outer.iter().find(|(t, _)| *t == "26").unwrap().1;
        let mut all = fields(account);
        // The format indicator is a "00" as well: the account comes first.
        all.extend(&outer);
        let (_, read) = all.iter().find(|(t, _)| *t == tag).unwrap();
        assert_eq!(*read, value, "{field}");
        assert_eq!(outer.len(), 10, "{field} adds no field");
    }
}

#[test]
fn a_payment_field_that_does_not_fit_is_refused_by_name() {
    for (field, _, value) in LONGEST {
        let longer = format!("{value}1");
        for wrong in ["", &longer, "\u{e9}\u{e9}", "a\n"] {
            let error = payment_with(field, wrong).to_emvco().unwrap_err();
            assert_eq!(error.field(), field, "{wrong:?}");
            assert!(error.to_string().starts_with(field));
        }
    }
    for wrong in ["1,50", "1.5.0", ".", "-1", "1e3", "0", "0.00"] {
        assert!(payment_with("amount", wrong).to_emvco().is_err(), "{wrong}");
    }
}

#[test]
fn a_long_merchant_name_never_sets_the_amount() {
    let name = format!("Shop1234554041.006001X62{:0>78}", "");
    let error = payment_with("merchant name", &name).to_emvco().unwrap_err();
    assert_eq!(
        error.to_string(),
        "merchant name: 1 to 25 printable ASCII characters are needed"
    );
}

// --- Contacts --------------------------------------------------------------

#[test]
fn a_contact_always_has_a_structured_name() {
    use qrc::payload::vcard::BusinessCard;
    let card = BusinessCard::new("Doe; Jane").to_vcard();
    assert!(card.contains("\r\nN:Doe\\; Jane;;;;\r\n"), "{card}");
    let card = BusinessCard::new("Jane Doe").name("Jane", "Doe").to_vcard();
    assert!(card.contains("\r\nN:Doe;Jane;;;\r\n"), "{card}");
}

#[test]
fn a_contact_keeps_its_web_address_as_it_is() {
    use qrc::payload::vcard::BusinessCard;
    let address = "https://example.com/?a=1,2;b";
    let card = BusinessCard::new("J").url(address).to_vcard();
    assert!(card.contains(&format!("\r\nURL:{address}\r\n")), "{card}");
    // A line ending would begin a property of its own.
    let card = BusinessCard::new("J")
        .url("https://a.example\r\nTEL:1")
        .to_vcard();
    assert!(
        card.contains("\r\nURL:https://a.exampleTEL:1\r\n"),
        "{card}"
    );
}
