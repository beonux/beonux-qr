// SPDX-FileCopyrightText: 2022-2026 QRC contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The one step behind the field of 256 elements and every check bit. It
//! needs nothing else, so that Anneal can read this file by itself.

/// One step of a long division in bits. `rest` moves up by one bit; when its
/// bit `top` leaves, `poly` is taken off. `rest` has at most `top + 1` bits,
/// and so has the answer.
pub(crate) const fn step(rest: u32, top: u32, poly: u32) -> u32 {
    (rest << 1) ^ ((rest >> top) * poly)
}
