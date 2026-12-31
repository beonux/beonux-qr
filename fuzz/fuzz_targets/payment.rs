// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A payment is refused, or a reader finds each field as it was given. The
//! input is the fields, one on each line.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use libfuzzer_sys::fuzz_target;
use qrc::payload::emvco::{MerchantAccount, MerchantPayment};

/// Two digits of tag, two of length, the value.
fn fields(mut text: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    while !text.is_empty() {
        let (length, rest) = (text[2..4].parse().unwrap(), &text[4..]);
        found.push((&text[..2], &rest[..length]));
        text = &rest[length..];
    }
    found
}

fuzz_target!(|input: &str| {
    let given: Vec<&str> = input.split('\n').collect();
    let [guid, id, category, currency, amount, country, name, city] = given[..] else {
        return;
    };
    let account = MerchantAccount::new(26, guid).merchant_id(id);
    let payment = MerchantPayment::new(account, currency, country, name, city)
        .category_code(category)
        .amount(amount);
    if let Ok(text) = payment.to_emvco() {
        let read = fields(&text);
        let end = [
            ("52", category),
            ("53", currency),
            ("54", amount),
            ("58", country),
            ("59", name),
            ("60", city),
        ];
        assert_eq!(read[..2], [("00", "01"), ("01", "12")]);
        assert_eq!(fields(read[2].1), [("00", guid), ("01", id)]);
        assert_eq!(read[3..9], end);
        assert_eq!((read.len(), read[9].0), (10, "63"));
    }
});
