#[path = "../src/parse.rs"]
mod parse;

#[path = "../src/zones.rs"]
mod zones;

use zones::offset_for;

const HOUR: i32 = 3600;

fn instant(text: &str) -> i64 {
    parse::parse_instant(text).expect("valid instant")
}

#[test]
fn berlin_uses_standard_time_in_winter() {
    assert_eq!(offset_for("Europe/Berlin", instant("2024-01-15T12:00Z")), Ok(HOUR));
}

#[test]
fn berlin_switches_at_the_spring_boundary() {
    assert_eq!(offset_for("Europe/Berlin", instant("2024-03-31T00:59Z")), Ok(HOUR));
    assert_eq!(
        offset_for("Europe/Berlin", instant("2024-03-31T01:00Z")),
        Ok(2 * HOUR)
    );
}

#[test]
fn berlin_switches_back_in_autumn() {
    assert_eq!(
        offset_for("Europe/Berlin", instant("2024-10-27T00:59Z")),
        Ok(2 * HOUR)
    );
    assert_eq!(offset_for("Europe/Berlin", instant("2024-10-27T01:00Z")), Ok(HOUR));
}

#[test]
fn london_tracks_the_european_rule() {
    assert_eq!(offset_for("Europe/London", instant("2024-01-15T12:00Z")), Ok(0));
    assert_eq!(offset_for("Europe/London", instant("2024-07-01T12:00Z")), Ok(HOUR));
}

#[test]
fn sydney_is_on_daylight_time_in_january() {
    assert_eq!(
        offset_for("Australia/Sydney", instant("2024-01-15T12:00Z")),
        Ok(11 * HOUR)
    );
    assert_eq!(
        offset_for("Australia/Sydney", instant("2024-07-01T12:00Z")),
        Ok(10 * HOUR)
    );
}

#[test]
fn new_york_follows_us_rules() {
    assert_eq!(
        offset_for("America/New_York", instant("2024-01-15T12:00Z")),
        Ok(-5 * HOUR)
    );
    assert_eq!(
        offset_for("America/New_York", instant("2024-07-01T12:00Z")),
        Ok(-4 * HOUR)
    );
}

#[test]
fn fixed_offset_zones_never_move() {
    assert_eq!(
        offset_for("Asia/Kolkata", instant("2024-01-15T12:00Z")),
        Ok(5 * HOUR + 1800)
    );
    assert_eq!(offset_for("UTC", instant("2024-07-01T12:00Z")), Ok(0));
}

#[test]
fn unknown_zone_is_rejected() {
    assert!(offset_for("Mars/Olympus", 0).is_err());
}

#[test]
fn offsets_and_local_time_render() {
    assert_eq!(parse::format_offset(-18000), "-05:00");
    assert_eq!(parse::format_offset(19800), "+05:30");
    assert_eq!(
        parse::format_local(instant("2024-07-01T09:00Z"), -4 * HOUR),
        "2024-07-01 05:00"
    );
}

#[test]
fn civil_round_trip() {
    let days = parse::days_from_civil(2024, 2, 29);
    assert_eq!(parse::civil_from_days(days), (2024, 2, 29));
    assert_eq!(parse::weekday(days), 4);
}
