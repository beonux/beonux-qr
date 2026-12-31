// SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! From modules to text for a terminal, two rows of modules in each line.

use crate::render::{full_width, QUIET};
use crate::{Color, QRCode, QrCode};

/// Whether a module is dark, counted from the edge of the quiet zone.
fn dark(code: &QrCode, x: usize, y: usize) -> bool {
    match (x.checked_sub(QUIET), y.checked_sub(QUIET)) {
        (Some(x), Some(y)) => x < code.width() && y < code.width() && code[(x, y)] == Color::Dark,
        _ => false,
    }
}

impl QRCode {
    /// Draws the code with half blocks for a terminal.
    ///
    /// Black and white are set outright, so that it scans on a dark and on a
    /// light terminal alike. Always square modules.
    ///
    /// # Panics
    ///
    /// When the data does not fit in a QR code. Check with
    /// [`try_to_qrcode`](Self::try_to_qrcode).
    ///
    /// ```
    /// use qrc::QRCode;
    ///
    /// let text = QRCode::from_string("https://qrclib.com".to_string()).to_terminal();
    /// assert_eq!(text.lines().count(), 17, "33 rows, two in each line");
    /// ```
    #[must_use]
    pub fn to_terminal(&self) -> String {
        let code = self.to_qrcode();
        let side = full_width(&code);
        let cell = |x: usize, y: usize| match (dark(&code, x, y), dark(&code, x, y + 1)) {
            (true, true) => '█',
            (true, false) => '▀',
            (false, true) => '▄',
            (false, false) => ' ',
        };
        (0..side)
            .step_by(2)
            .map(|y| {
                let row: String = (0..side).map(|x| cell(x, y)).collect();
                format!("\x1b[38;2;0;0;0;48;2;255;255;255m{row}\x1b[0m\n")
            })
            .collect()
    }
}
