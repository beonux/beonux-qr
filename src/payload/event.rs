// SPDX-FileCopyrightText: 2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! An event for the calendar (iCalendar, RFC 5545).
//!
//! ```
//! use qrc::payload::event::Event;
//!
//! let event = Event::new("Opening night", "20270214T190000Z", "20270214T220000Z")
//!     .location("Main Street 1, Springfield");
//! assert!(event.to_ical()?.contains("SUMMARY:Opening night\r\n"));
//! # Ok::<(), qrc::payload::event::TimeError>(())
//! ```

use super::vcard::escape;

/// A time that is not written `YYYYMMDDTHHMMSS`, with a `Z` behind it for UTC,
/// or an end before the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeError;

impl core::fmt::Display for TimeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("times are written YYYYMMDDTHHMMSS, both with or both without Z, start first")
    }
}

impl std::error::Error for TimeError {}

/// One event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    name: String,
    start: String,
    end: String,
    location: Option<String>,
}

/// Whether `text` has the form `YYYYMMDDTHHMMSS` with possible values.
fn is_time(text: &str) -> bool {
    let digits = |(i, b): (usize, u8)| {
        if i == 8 {
            b == b'T'
        } else {
            b.is_ascii_digit()
        }
    };
    if text.len() != 15 || !text.bytes().enumerate().all(digits) {
        return false;
    }
    let part = |from: usize| text[from..from + 2].parse::<u8>().unwrap_or(99);
    let day = (1..=12).contains(&part(4)) && (1..=31).contains(&part(6));
    day && part(9) <= 23 && part(11) <= 59 && part(13) <= 59
}

impl Event {
    /// An event from `start` to `end`, each as `YYYYMMDDTHHMMSS`: with a `Z`
    /// behind it in UTC, without it in the time of the phone.
    #[must_use]
    pub fn new(name: impl Into<String>, start: impl Into<String>, end: impl Into<String>) -> Self {
        Event {
            name: name.into(),
            start: start.into(),
            end: end.into(),
            location: None,
        }
    }

    /// Sets the place.
    #[must_use]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// The event as text for a code.
    ///
    /// # Errors
    ///
    /// Returns [`TimeError`] when a time is not written as asked for, or when
    /// the event ends before it starts.
    pub fn to_ical(&self) -> Result<String, TimeError> {
        let bare = |time: &str| time.strip_suffix('Z').unwrap_or(time).to_string();
        let (start, end) = (bare(&self.start), bare(&self.end));
        let alike = self.start.ends_with('Z') == self.end.ends_with('Z');
        if !alike || !is_time(&start) || !is_time(&end) || end < start {
            return Err(TimeError);
        }
        let place = self.location.as_ref();
        let place = place.map_or(String::new(), |l| format!("LOCATION:{}\r\n", escape(l)));
        Ok(format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nSUMMARY:{}\r\n{place}\
             DTSTART:{}\r\nDTEND:{}\r\nEND:VEVENT\r\nEND:VCALENDAR",
            escape(&self.name),
            self.start,
            self.end
        ))
    }
}
