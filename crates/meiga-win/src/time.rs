//! The date and time of the clock of the computer (subphase 7.3): meiga
//! names with them the copy of a saved session that it cannot read
//! (ADR 0051).

use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

/// A date and a time of the clock of the computer, in its time zone, as
/// Windows shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: u16,
    /// From 1, January, to 12.
    pub month: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
}

/// The date and the time now.
pub fn now() -> LocalTime {
    let mut time = SYSTEMTIME::default();
    // SAFETY: `time` is a valid SYSTEMTIME for GetLocalTime to fill in.
    unsafe { GetLocalTime(&mut time) };
    LocalTime {
        year: time.wYear,
        month: time.wMonth,
        day: time.wDay,
        hour: time.wHour,
        minute: time.wMinute,
        second: time.wSecond,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_now_is_a_date_and_a_time_of_the_clock() {
        let time = now();
        assert!(time.year >= 2026, "{time:?}");
        assert!((1..=12).contains(&time.month), "{time:?}");
        assert!((1..=31).contains(&time.day), "{time:?}");
        assert!(
            time.hour < 24 && time.minute < 60 && time.second < 60,
            "{time:?}"
        );
    }
}
