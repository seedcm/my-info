//! Small, dependency-free time helpers.
//!
//! Timestamps are always emitted as UTC ISO-8601 in JSON so that consumers do
//! not have to guess a timezone.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Seconds since the Unix epoch, clamped to the representable range.
pub fn unix_secs(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs().min(i64::MAX as u64) as i64,
        Err(error) => {
            let secs = error.duration().as_secs().min(i64::MAX as u64) as i64;
            -secs
        }
    }
}

/// Format a [`SystemTime`] as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn iso8601(time: SystemTime) -> String {
    let secs = unix_secs(time);
    let days = secs.div_euclid(86_400);
    let seconds_of_day = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Current time as an ISO-8601 UTC timestamp.
pub fn now_iso8601() -> String {
    iso8601(SystemTime::now())
}

/// Format a duration in seconds as a compact, human value.
pub fn format_duration(total_secs: u64) -> String {
    let days = total_secs / 86_400;
    let hours = (total_secs % 86_400) / 3_600;
    let minutes = (total_secs % 3_600) / 60;
    let seconds = total_secs % 60;

    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else if minutes > 0 {
        format!("{minutes}m {seconds}s")
    } else {
        format!("{seconds}s")
    }
}

/// Convert a Unix day number to a proleptic Gregorian date.
///
/// Implementation of Howard Hinnant's `civil_from_days` algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}

/// Add a number of seconds to a [`SystemTime`], saturating on overflow.
pub fn add_secs(time: SystemTime, secs: u64) -> SystemTime {
    time.checked_add(Duration::from_secs(secs)).unwrap_or(time)
}

/// Build a UTC ISO-8601 timestamp from calendar parts.
pub fn iso8601_from_parts(
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> Option<String> {
    let secs = unix_from_parts(year, month, day, hour, minute, second)?;
    Some(iso8601(
        UNIX_EPOCH + Duration::from_secs(secs.max(0) as u64),
    ))
}

/// Convert UTC calendar parts to seconds since the Unix epoch.
pub fn unix_from_parts(
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> Option<i64> {
    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => return None,
    };
    if day == 0 || day > max_day {
        return None;
    }
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour as i64 * 3_600 + minute as i64 * 60 + second as i64)
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = (year - era * 400) as u64;
    let month = month as i64;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy as u64;
    era * 146_097 + doe as i64 - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(secs: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(secs)
    }

    #[test]
    fn formats_epoch() {
        assert_eq!(iso8601(at(0)), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn formats_known_dates() {
        assert_eq!(iso8601(at(946_684_800)), "2000-01-01T00:00:00Z");
        assert_eq!(iso8601(at(1_704_067_200)), "2024-01-01T00:00:00Z");
        assert_eq!(iso8601(at(1_709_164_800)), "2024-02-29T00:00:00Z");
        assert_eq!(iso8601(at(1_700_000_000)), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration(0), "0s");
        assert_eq!(format_duration(42), "42s");
        assert_eq!(format_duration(125), "2m 5s");
        assert_eq!(format_duration(3_725), "1h 2m");
        assert_eq!(format_duration(90_061), "1d 1h");
    }
}
