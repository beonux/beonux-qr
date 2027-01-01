// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A transfer in euro that European banking apps fill in (EPC069-12), with the
//! check digits of the account looked at before anything is printed.
//!
//! Run: `cargo run --example transfer`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use qrc::payload::{SepaError, SepaPayment};

fn main() -> Result<(), SepaError> {
    let invoice = SepaPayment::new("Example Shop", "DE89 3704 0044 0532 0130 00")
        .bic("COBADEFFXXX")
        .amount("12.30")
        .purpose("GDDS")
        .reference("RF18539007547034")
        .note("Thank you");
    println!("{}\n", invoice.to_text()?);
    // At the level M that the rules for these codes ask for.
    println!("{}", invoice.to_code()?.to_terminal());

    // With words in place of a reference.
    let words = SepaPayment::new("Example Shop", "DE89370400440532013000")
        .amount("5.00")
        .text("Invoice 2027-001");
    println!("{}\n", words.to_text()?);

    let typo = SepaPayment::new("Example Shop", "DE89370400440532013001").to_text();
    let error = typo.unwrap_err();
    println!("A mistyped account: {error} (field: {})", error.field());
    Ok(())
}
