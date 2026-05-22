//! Parsing and formatting helpers for civil dates and UTC instants.

/// Convert a civil date to days since 1970-01-01.
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = ((month + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Convert days since 1970-01-01 back to a civil date.
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// Weekday index for a day number, where 0 is Sunday.
pub fn weekday(days: i64) -> u32 {
    (days + 4).rem_euclid(7) as u32
}

fn field<'a>(parts: &mut impl Iterator<Item = &'a str>, label: &str) -> Result<i64, String> {
    let raw = parts.next().ok_or_else(|| format!("missing {label}"))?;
    raw.parse::<i64>()
        .map_err(|_| format!("invalid {label}: {raw:?}"))
}

/// Parse an ISO-8601 UTC instant such as `2024-03-31T01:30Z` into epoch seconds.
pub fn parse_instant(input: &str) -> Result<i64, String> {
    let text = input.trim();
    let (date, time) = text
        .split_once('T')
        .ok_or_else(|| format!("expected <date>T<time>Z, got {text:?}"))?;
    let time = time
        .strip_suffix('Z')
        .or_else(|| time.strip_suffix('z'))
        .ok_or_else(|| format!("instant must end with Z: {text:?}"))?;
    let mut date_parts = date.split('-');
    let year = field(&mut date_parts, "year")?;
    let month = field(&mut date_parts, "month")?;
    let day = field(&mut date_parts, "day")?;
    let mut time_parts = time.split(':');
    let hour = field(&mut time_parts, "hour")?;
    let minute = field(&mut time_parts, "minute")?;
    let second = match time_parts.next() {
        Some(raw) => raw
            .parse::<i64>()
            .map_err(|_| format!("invalid second: {raw:?}"))?,
        None => 0,
    };
    let in_range = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && (0..=23).contains(&hour)
        && (0..=59).contains(&minute)
        && (0..=59).contains(&second);
    if !in_range {
        return Err(format!("field out of range in {text:?}"));
    }
    Ok(days_from_civil(year, month as u32, day as u32) * 86400 + hour * 3600 + minute * 60 + second)
}

/// Render a signed offset in seconds as `+HH:MM` or `-HH:MM`.
pub fn format_offset(offset: i32) -> String {
    let sign = if offset < 0 { '-' } else { '+' };
    let total = offset.abs();
    format!("{sign}{:02}:{:02}", total / 3600, (total % 3600) / 60)
}

/// Render the local wall time for an instant and offset.
pub fn format_local(epoch: i64, offset: i32) -> String {
    let total = epoch + offset as i64;
    let days = total.div_euclid(86400);
    let seconds = total.rem_euclid(86400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        seconds / 3600,
        (seconds % 3600) / 60
    )
}
