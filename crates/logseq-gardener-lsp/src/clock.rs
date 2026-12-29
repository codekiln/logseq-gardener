//! Today's date and the time of day where the server runs.
//!
//! Logseq names a journal by the local date, so `[[today` and `lsg.openJournal` need the
//! local calendar day, and a `CLOCK:` line writes the local time. The standard library gives
//! only the time in UTC; [`now`] asks the operating system for the local time and falls back
//! to UTC when it gives none.

use std::time::{SystemTime, UNIX_EPOCH};

use logseq_gardener_sdk::index::ClockTime;
use logseq_gardener_sdk::journals::JournalDate;
use logseq_gardener_sdk::query_clock::{LocalClock, TimeOfDay, fixed_offset_millis};

/// The local date.
pub(crate) fn today() -> JournalDate {
    local().map_or_else(|| utc().0, |(date, ..)| date)
}

/// The local date and time of day.
pub(crate) fn now() -> ClockTime {
    let (date, hour, minute, second) = local().unwrap_or_else(utc);
    ClockTime::new(date, hour, minute, second)
        .unwrap_or_else(|| ClockTime::new(date, 0, 0, 0).expect("midnight is a time of day"))
}

/// How many seconds the local time is ahead of UTC, to the minute: `0` where the operating
/// system gives no local time.
pub(crate) fn utc_offset() -> i64 {
    let seconds = |(date, hour, minute, second): (JournalDate, u8, u8, u8)| {
        date.unix_days() * 86_400
            + i64::from(hour) * 3_600
            + i64::from(minute) * 60
            + i64::from(second)
    };
    let Some(local) = local() else {
        return 0;
    };
    let difference = seconds(local) - seconds(utc());
    (difference as f64 / 60.0).round() as i64 * 60
}

/// The milliseconds since the Unix epoch, as JavaScript's `Date.now()` gives them, which
/// Logseq writes into the name of a pasted file.
pub(crate) fn unix_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

/// The Unix milliseconds of the start of the next local day after `now_ms`, the time Logseq
/// schedules a Forgotten flashcard for. On Unix, `mktime` applies the operating system's time
/// zone rules, so a day that starts or ends daylight saving time gets its own offset. Elsewhere
/// this function adds a day using today's offset from UTC.
pub(crate) fn next_local_midnight_millis(now_ms: i64) -> i64 {
    #[cfg(unix)]
    if let Some(ms) = unix_next_midnight(now_ms) {
        return ms;
    }
    // Elsewhere, tomorrow's date at midnight with today's offset from UTC.
    let (date, hour, minute, second) = local().unwrap_or_else(utc);
    let local_seconds = date.unix_days() * 86_400
        + i64::from(hour) * 3_600
        + i64::from(minute) * 60
        + i64::from(second);
    let offset = local_seconds - now_ms.div_euclid(1_000);
    ((date.unix_days() + 1) * 86_400 - offset) * 1_000
}

#[cfg(unix)]
// `time_t` is narrower than `i64` on some platforms.
#[allow(clippy::useless_conversion)]
fn unix_next_midnight(now_ms: i64) -> Option<i64> {
    let seconds = libc::time_t::try_from(now_ms.div_euclid(1_000)).ok()?;
    let mut parts = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: `localtime_r` reads `seconds` and writes `parts`, and both pointers are valid
    // for the call. It returns null when it wrote nothing.
    let mut parts = unsafe {
        if libc::localtime_r(&seconds, parts.as_mut_ptr()).is_null() {
            return None;
        }
        parts.assume_init()
    };
    parts.tm_mday += 1;
    parts.tm_hour = 0;
    parts.tm_min = 0;
    parts.tm_sec = 0;
    parts.tm_isdst = -1;
    // SAFETY: `mktime` reads and normalizes the `tm` it is given, which is valid for the call.
    let midnight = unsafe { libc::mktime(&mut parts) };
    (midnight != -1).then(|| i64::from(midnight) * 1_000)
}

/// The operating system's clock and time zone, for a query's inputs in milliseconds.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SystemClock;

impl LocalClock for SystemClock {
    fn now_millis(&self) -> i64 {
        i64::try_from(unix_millis()).unwrap_or(i64::MAX)
    }

    /// On Unix, `mktime` applies the time zone's rules on `date`, as JavaScript's
    /// `Date.setHours` does, so a day in daylight saving time gets its own offset. Elsewhere
    /// this uses today's offset from UTC.
    fn local_millis(&self, date: JournalDate, time: TimeOfDay) -> i64 {
        #[cfg(unix)]
        if let Some(ms) = unix_local_millis(date, time) {
            return ms;
        }
        fixed_offset_millis(date, time, utc_offset())
    }
}

#[cfg(unix)]
// `time_t` is narrower than `i64` on some platforms.
#[allow(clippy::useless_conversion)]
fn unix_local_millis(date: JournalDate, time: TimeOfDay) -> Option<i64> {
    // SAFETY: an all-zero `tm` is valid; every field `mktime` reads is set below.
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    parts.tm_year = date.year() - 1900;
    parts.tm_mon = i32::from(date.month()) - 1;
    parts.tm_mday = i32::from(date.day());
    parts.tm_hour = i32::try_from(time.hour).ok()?;
    parts.tm_min = i32::try_from(time.minute).ok()?;
    parts.tm_sec = i32::try_from(time.second).ok()?;
    parts.tm_isdst = -1;
    // SAFETY: `mktime` reads and normalizes the `tm` it is given, which is valid for the call.
    let seconds = unsafe { libc::mktime(&mut parts) };
    (seconds != -1).then(|| i64::from(seconds) * 1_000 + i64::from(time.millisecond))
}

/// The date and time of day in UTC.
fn utc() -> (JournalDate, u8, u8, u8) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let day = seconds % 86_400;
    (
        JournalDate::from_unix_days((seconds / 86_400) as i64),
        (day / 3_600) as u8,
        (day % 3_600 / 60) as u8,
        (day % 60) as u8,
    )
}

#[cfg(unix)]
fn local() -> Option<(JournalDate, u8, u8, u8)> {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let seconds = libc::time_t::try_from(seconds).ok()?;
    let mut parts = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: `localtime_r` reads `seconds` and writes `parts`, and both pointers are valid
    // for the call. It returns null when it wrote nothing.
    let parts = unsafe {
        if libc::localtime_r(&seconds, parts.as_mut_ptr()).is_null() {
            return None;
        }
        parts.assume_init()
    };
    Some((
        JournalDate::new(
            parts.tm_year + 1900,
            u8::try_from(parts.tm_mon + 1).ok()?,
            u8::try_from(parts.tm_mday).ok()?,
        )?,
        u8::try_from(parts.tm_hour).ok()?,
        u8::try_from(parts.tm_min).ok()?,
        // A leap second reads as 60.
        u8::try_from(parts.tm_sec.min(59)).ok()?,
    ))
}

#[cfg(windows)]
fn local() -> Option<(JournalDate, u8, u8, u8)> {
    /// Windows' `SYSTEMTIME`. The call fills every field; the date and time need six.
    #[repr(C)]
    #[derive(Default)]
    #[allow(dead_code)]
    struct LocalTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(time: *mut LocalTime);
    }
    let mut time = LocalTime::default();
    // SAFETY: `GetLocalTime` writes one `SYSTEMTIME` to the pointer, which is valid for the
    // call.
    unsafe { GetLocalTime(&mut time) };
    Some((
        JournalDate::new(
            i32::from(time.year),
            u8::try_from(time.month).ok()?,
            u8::try_from(time.day).ok()?,
        )?,
        u8::try_from(time.hour).ok()?,
        u8::try_from(time.minute).ok()?,
        u8::try_from(time.second).ok()?,
    ))
}

#[cfg(not(any(unix, windows)))]
fn local() -> Option<(JournalDate, u8, u8, u8)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_midnight_is_within_a_day() {
        let now = unix_millis() as i64;
        let midnight = next_local_midnight_millis(now);
        assert!(midnight > now && midnight - now <= 25 * 3_600_000);
    }

    /// New York moves to daylight saving time on 2026-03-08, so that day is 23 hours long.
    /// The test runs itself again with `TZ` set, because the time zone is process-wide.
    #[cfg(unix)]
    #[test]
    fn the_next_midnight_follows_daylight_saving() {
        if std::env::var_os("LSG_CLOCK_TEST_CHILD").is_some() {
            assert_eq!(
                next_local_midnight_millis(1_772_913_600_000),
                1_772_946_000_000
            );
            assert_eq!(
                next_local_midnight_millis(1_772_971_200_000),
                1_773_028_800_000
            );
            return;
        }
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "clock::tests::the_next_midnight_follows_daylight_saving",
            ])
            .env("TZ", "America/New_York")
            .env("LSG_CLOCK_TEST_CHILD", "1")
            .status()
            .unwrap();
        assert!(status.success());
    }

    /// New York leaves daylight saving time on 2026-11-01, so 2026-10-31 starts at 04:00 UTC
    /// and 2026-11-03 at 05:00 UTC, as `Date.setHours` gives them in Logseq.
    #[cfg(unix)]
    #[test]
    fn a_local_time_follows_daylight_saving() {
        if std::env::var_os("LSG_CLOCK_TEST_CHILD").is_some() {
            let day = |month, day| JournalDate::new(2026, month, day).unwrap();
            let clock = SystemClock;
            assert_eq!(
                clock.local_millis(day(10, 31), TimeOfDay::START),
                1793419200000
            );
            assert_eq!(
                clock.local_millis(day(11, 3), TimeOfDay::START),
                1793682000000
            );
            assert_eq!(
                clock.local_millis(day(11, 3), TimeOfDay::new(12, 30, 0, 250)),
                1793727000250
            );
            return;
        }
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "clock::tests::a_local_time_follows_daylight_saving",
            ])
            .env("TZ", "America/New_York")
            .env("LSG_CLOCK_TEST_CHILD", "1")
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn the_local_date_is_within_a_day_of_the_utc_date() {
        let (local, ..) = local().expect("the operating system gives a local date");
        // Time zones run from UTC-12 to UTC+14.
        assert!((local.unix_days() - utc().0.unix_days()).abs() <= 1);
    }
}
