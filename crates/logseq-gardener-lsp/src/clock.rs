//! Today's date where the server runs.
//!
//! Logseq names a journal by the local date, so `[[today` and `lsg.openJournal` need the
//! local calendar day. The standard library gives only the time in UTC; [`today`] asks the
//! operating system for the local date and falls back to the UTC date when it gives none.

use std::time::{SystemTime, UNIX_EPOCH};

use logseq_gardener_sdk::journals::JournalDate;

/// The local date.
pub(crate) fn today() -> JournalDate {
    local().unwrap_or_else(utc)
}

/// The date in UTC.
fn utc() -> JournalDate {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    JournalDate::from_unix_days((seconds / 86_400) as i64)
}

#[cfg(unix)]
fn local() -> Option<JournalDate> {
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
    JournalDate::new(
        parts.tm_year + 1900,
        u8::try_from(parts.tm_mon + 1).ok()?,
        u8::try_from(parts.tm_mday).ok()?,
    )
}

#[cfg(windows)]
fn local() -> Option<JournalDate> {
    /// Windows' `SYSTEMTIME`. The call fills every field; the date needs three of them.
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
    JournalDate::new(
        i32::from(time.year),
        u8::try_from(time.month).ok()?,
        u8::try_from(time.day).ok()?,
    )
}

#[cfg(not(any(unix, windows)))]
fn local() -> Option<JournalDate> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_local_date_is_within_a_day_of_the_utc_date() {
        let local = local().expect("the operating system gives a local date");
        // Time zones run from UTC-12 to UTC+14.
        assert!((local.unix_days() - utc().unix_days()).abs() <= 1);
    }
}
