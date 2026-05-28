//! Fixed time zone table with the daylight saving rules we support.

use crate::parse::{civil_from_days, days_from_civil, weekday};

/// Zone names accepted by [`offset_for`], in display order.
pub const ZONE_NAMES: &[&str] = &[
    "UTC",
    "Europe/London",
    "Europe/Berlin",
    "America/New_York",
    "America/Los_Angeles",
    "Asia/Kolkata",
    "Australia/Sydney",
];

/// All zone names known to the built-in table.
pub fn zone_names() -> &'static [&'static str] {
    ZONE_NAMES
}

/// UTC offset in seconds for `zone` at the given epoch second.
pub fn offset_for(zone: &str, epoch: i64) -> Result<i32, String> {
    match zone {
        "UTC" => Ok(0),
        "Europe/London" => Ok(european(epoch, 0)),
        "Europe/Berlin" => Ok(european(epoch, 3600)),
        "America/New_York" => Ok(american(epoch, -5 * 3600)),
        "America/Los_Angeles" => Ok(american(epoch, -8 * 3600)),
        "Asia/Kolkata" => Ok(19800),
        "Australia/Sydney" => Ok(sydney(epoch)),
        other => Err(format!(
            "unknown zone {other:?}; run --list to see the built-in zones"
        )),
    }
}

fn year_of(epoch: i64) -> i64 {
    civil_from_days(epoch.div_euclid(86400)).0
}

fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(year) => 29,
        _ => 28,
    }
}

fn last_sunday(year: i64, month: u32) -> i64 {
    let mut day = days_from_civil(year, month, days_in_month(year, month));
    while weekday(day) != 0 {
        day -= 1;
    }
    day
}

fn nth_sunday(year: i64, month: u32, nth: i64) -> i64 {
    let first = days_from_civil(year, month, 1);
    let offset = (7 - weekday(first) as i64) % 7;
    first + offset + (nth - 1) * 7
}

fn european(epoch: i64, standard: i32) -> i32 {
    let year = year_of(epoch);
    let start = last_sunday(year, 3) * 86400 + 3600;
    let end = last_sunday(year, 10) * 86400 + 3600;
    if epoch >= start && epoch < end {
        standard + 3600
    } else {
        standard
    }
}

fn american(epoch: i64, standard: i32) -> i32 {
    let year = year_of(epoch);
    let start = nth_sunday(year, 3, 2) * 86400 + 7 * 3600;
    let end = nth_sunday(year, 11, 1) * 86400 + 6 * 3600;
    if epoch >= start && epoch < end {
        standard + 3600
    } else {
        standard
    }
}

fn sydney(epoch: i64) -> i32 {
    let year = year_of(epoch);
    let end = (nth_sunday(year, 4, 1) - 1) * 86400 + 16 * 3600;
    let start = (nth_sunday(year, 10, 1) - 1) * 86400 + 16 * 3600;
    if epoch < end || epoch >= start {
        11 * 3600
    } else {
        10 * 3600
    }
}
