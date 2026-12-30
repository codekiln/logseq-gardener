//! The current time and the local time zone, for the inputs of an advanced query that
//! Logseq resolves to milliseconds, such as `:right-now-ms` and `:-1w-start`.
//!
//! Logseq sets such a time with JavaScript's `Date.setHours`, which uses the local time
//! zone's offset on the day it sets. The SDK has no platform code to read the time zone, so
//! a caller that knows it, such as `lsg lsp`, gives a [`LocalClock`]; [`UtcClock`] reads
//! local time as UTC.
use std::fmt::Debug;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::journals::JournalDate;

/// A time of day: hour, minute, second and millisecond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeOfDay {
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub millisecond: u32,
}

impl TimeOfDay {
    pub const START: Self = Self::new(0, 0, 0, 0);
    pub const END: Self = Self::new(23, 59, 59, 999);

    pub const fn new(hour: u32, minute: u32, second: u32, millisecond: u32) -> Self {
        Self {
            hour,
            minute,
            second,
            millisecond,
        }
    }

    /// The milliseconds since midnight, with no change of offset during the day.
    pub fn millis(self) -> i64 {
        ((i64::from(self.hour) * 60 + i64::from(self.minute)) * 60 + i64::from(self.second)) * 1_000
            + i64::from(self.millisecond)
    }
}

/// The current time and the local time zone.
pub trait LocalClock: Debug + Send + Sync {
    /// The milliseconds since the Unix epoch now, as JavaScript's `Date.now()` gives them.
    fn now_millis(&self) -> i64;

    /// The milliseconds since the Unix epoch of `time` on the local `date`.
    fn local_millis(&self, date: JournalDate, time: TimeOfDay) -> i64;
}

/// The system time, with local time read as UTC.
#[derive(Clone, Copy, Debug, Default)]
pub struct UtcClock;

impl LocalClock for UtcClock {
    fn now_millis(&self) -> i64 {
        system_millis()
    }

    fn local_millis(&self, date: JournalDate, time: TimeOfDay) -> i64 {
        fixed_offset_millis(date, time, 0)
    }
}

/// A clock stopped at `now`, with local time `utc_offset` seconds east of UTC, for tests.
#[derive(Clone, Copy, Debug)]
pub struct FixedClock {
    pub now: i64,
    pub utc_offset: i64,
}

impl LocalClock for FixedClock {
    fn now_millis(&self) -> i64 {
        self.now
    }

    fn local_millis(&self, date: JournalDate, time: TimeOfDay) -> i64 {
        fixed_offset_millis(date, time, self.utc_offset)
    }
}

/// The milliseconds since the Unix epoch of `time` on `date` at `utc_offset` seconds east of
/// UTC.
pub fn fixed_offset_millis(date: JournalDate, time: TimeOfDay, utc_offset: i64) -> i64 {
    date.unix_days() * 86_400_000 + time.millis() - utc_offset * 1_000
}

/// The milliseconds since the Unix epoch now.
pub fn system_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixed_offset_moves_local_midnight() {
        let date = JournalDate::new(2026, 12, 29).unwrap();
        let utc = fixed_offset_millis(date, TimeOfDay::START, 0);
        assert_eq!(utc, 1_798_502_400_000);
        assert_eq!(
            fixed_offset_millis(date, TimeOfDay::START, -5 * 3_600),
            utc + 5 * 3_600_000
        );
        assert_eq!(
            fixed_offset_millis(date, TimeOfDay::END, 0),
            utc + 86_400_000 - 1
        );
    }
}
