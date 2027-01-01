// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A transfer or an account is refused, or a reader finds each field as it
//! was given. The input is the fields, one behind each zero byte.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use libfuzzer_sys::fuzz_target;
use qrc::payload::otp::OneTimePassword;
use qrc::payload::sepa::SepaPayment;

fn transfer(given: [&str; 8]) {
    let [name, iban, bic, amount, purpose, reference, text, note] = given;
    let payment = SepaPayment::new(name, iban)
        .bic(bic)
        .amount(amount)
        .purpose(purpose)
        .reference(reference)
        .text(text)
        .note(note);
    let Ok(written) = payment.to_text() else {
        return;
    };
    assert!(written.len() <= 331 && !written.ends_with('\n'));
    let mut lines: Vec<&str> = written.split('\n').collect();
    lines.resize(lines.len().max(12), "");
    let money = lines[7].strip_prefix("EUR").unwrap_or("");
    assert_eq!((lines.len(), lines[5], money), (12, name, amount));
    assert_eq!(lines[8..], [purpose, reference, text, note]);
    if let Ok(code) = payment.to_code() {
        assert!(code.to_qrcode().version() <= 13);
    }
}

fuzz_target!(|input: &str| {
    let given: Vec<&str> = input.split('\0').collect();
    if let [issuer, account, secret] = given[..] {
        if let Ok(address) = OneTimePassword::new(issuer, account, secret).to_uri() {
            assert!(address.is_ascii() && address.matches(['?', '#']).count() == 1);
            assert_eq!(address.matches('&').count(), 1);
        }
    }
    if let Ok(given) = given.try_into() {
        transfer(given);
    }
});
