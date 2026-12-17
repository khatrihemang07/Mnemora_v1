//! Local days and times in the device's IANA time zone. Instants are stored as epoch milliseconds
//! (UTC); a Tool shows them, and reads a day the person names, in the zone the client sends.

use jiff::{Timestamp, civil::Date, tz::TimeZone};

/// A local date and time as a Tool shows it: `2026-10-27 23:50`.
const MINUTE_FORMAT: &str = "%Y-%m-%d %H:%M";
/// A local day, `2026-10-27`.
const DAY_FORMAT: &str = "%Y-%m-%d";
/// A local time of day, `23:50`.
const CLOCK_FORMAT: &str = "%H:%M";

/// The zone an IANA name refers to, if the bundled tz data knows it.
fn zone(time_zone: &str) -> Option<TimeZone> {
    TimeZone::get(time_zone).ok()
}

/// The instant as `format` reads it in `time_zone`, or `None` when either is unknown.
fn read(ms: i64, time_zone: &str, format: &str) -> Option<String> {
    let at = Timestamp::from_millisecond(ms).ok()?;
    Some(at.to_zoned(zone(time_zone)?).strftime(format).to_string())
}

/// The instant as `YYYY-MM-DD HH:MM` in `time_zone`, or `None` when either is unknown.
pub fn minute(ms: i64, time_zone: &str) -> Option<String> {
    read(ms, time_zone, MINUTE_FORMAT)
}

/// The local day of the instant in `time_zone`, `YYYY-MM-DD`, or `None` when either is unknown.
pub fn day(ms: i64, time_zone: &str) -> Option<String> {
    read(ms, time_zone, DAY_FORMAT)
}

/// The local time of day of the instant in `time_zone`, `HH:MM`, or `None` when either is unknown.
pub fn clock(ms: i64, time_zone: &str) -> Option<String> {
    read(ms, time_zone, CLOCK_FORMAT)
}

/// Minutes the zone is ahead of UTC at the instant, or `None` when the zone is unknown.
pub fn offset_minutes(ms: i64, time_zone: &str) -> Option<i32> {
    let at = Timestamp::from_millisecond(ms).ok()?;
    Some(zone(time_zone)?.to_offset(at).seconds() / 60)
}

/// The instant `day` (`YYYY-MM-DD`) starts in `time_zone`, in epoch milliseconds. Midnight, or the
/// first moment of the day where the zone skips midnight.
pub fn day_start(day: &str, time_zone: &str) -> Option<i64> {
    let date: Date = day.parse().ok()?;
    let start = date.to_zoned(zone(time_zone)?).ok()?;
    Some(start.timestamp().as_millisecond())
}

/// The instant the day after `day` starts in `time_zone`: the end, not included, of `day`.
pub fn day_end(day: &str, time_zone: &str) -> Option<i64> {
    let next = day.parse::<Date>().ok()?.tomorrow().ok()?;
    day_start(&next.to_string(), time_zone)
}

/// Whether `day` is a real calendar date written `YYYY-MM-DD`.
pub fn is_day(day: &str) -> bool {
    day.len() == 10 && day.parse::<Date>().is_ok()
}

/// A time of day written `HH:MM`, 00:00 to 23:59.
pub fn is_time(time: &str) -> bool {
    let b = time.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 2 || c.is_ascii_digit())
        && time[0..2].parse::<u32>().is_ok_and(|h| h < 24)
        && time[3..5].parse::<u32>().is_ok_and(|m| m < 60)
}

/// How many days `day` is after `from` (negative before it), or `None` when either is not a real
/// date.
pub fn days_after(from: &str, day: &str) -> Option<i64> {
    let (from, day) = (from.parse::<Date>().ok()?, day.parse::<Date>().ok()?);
    Some(i64::from(day.since(from).ok()?.get_days()))
}

/// The day before `day` (`YYYY-MM-DD`), or `None` when `day` is not a real date.
pub fn previous_day(day: &str) -> Option<String> {
    Some(day.parse::<Date>().ok()?.yesterday().ok()?.to_string())
}

/// A day as a person reads it, `Tue 15 Dec`, or `None` when `day` is not a real date.
pub fn short_day(day: &str) -> Option<String> {
    Some(day.parse::<Date>().ok()?.strftime("%a %-d %b").to_string())
}

/// A day's month as a person reads it, `Dec 2026`, or `None` when `day` is not a real date.
pub fn short_month(day: &str) -> Option<String> {
    Some(day.parse::<Date>().ok()?.strftime("%b %Y").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-10-27 18:20 UTC, which is 23:50 in Kolkata and 14:20 in New York.
    const KOLKATA_2350: i64 = 1_793_125_200_000;
    /// 2026-10-28 03:50 UTC, which is 23:50 on the 27th in New York (EDT, UTC-4).
    const NEW_YORK_2350: i64 = 1_793_159_400_000;

    #[test]
    fn days_after_counts_calendar_days() {
        assert_eq!(days_after("2026-12-16", "2026-12-19"), Some(3));
        assert_eq!(days_after("2026-12-16", "2026-12-15"), Some(-1));
        assert_eq!(days_after("2026-12-30", "2027-01-02"), Some(3));
        assert_eq!(days_after("2026-12-16", "soon"), None);
    }

    #[test]
    fn an_instant_reads_in_the_named_zone_not_in_utc() {
        assert_eq!(
            minute(KOLKATA_2350, "Asia/Kolkata").unwrap(),
            "2026-10-27 23:50"
        );
        assert_eq!(
            minute(NEW_YORK_2350, "America/New_York").unwrap(),
            "2026-10-27 23:50"
        );
        assert_eq!(minute(NEW_YORK_2350, "UTC").unwrap(), "2026-10-28 03:50");
    }

    #[test]
    fn an_unknown_zone_or_instant_has_no_local_reading() {
        assert_eq!(minute(NEW_YORK_2350, "Mars/Olympus"), None);
        assert_eq!(minute(i64::MAX, "UTC"), None);
    }

    #[test]
    fn a_day_starts_and_ends_at_its_local_midnight() {
        // New York is EDT (UTC-4) on the 27th: midnight is 04:00 UTC.
        assert_eq!(
            day_start("2026-10-27", "America/New_York"),
            Some(1_793_073_600_000)
        );
        assert_eq!(
            day_end("2026-10-27", "America/New_York"),
            Some(1_793_160_000_000)
        );
        assert_eq!(day_start("2026-10-27", "Mars/Olympus"), None);
        assert_eq!(day_start("2026-13-01", "UTC"), None);
    }

    #[test]
    fn days_are_checked_stepped_back_and_worded() {
        assert!(is_day("2026-12-15"));
        assert!(!is_day("2026-02-30"));
        assert!(!is_day("2026-1-5"));
        assert_eq!(previous_day("2026-01-01").as_deref(), Some("2025-12-31"));
        assert_eq!(short_day("2026-12-15").as_deref(), Some("Tue 15 Dec"));
        assert_eq!(short_month("2026-12-01").as_deref(), Some("Dec 2026"));
        assert_eq!(previous_day("nope"), None);
    }

    #[test]
    fn the_offset_is_the_zones_at_that_instant_and_unknown_zones_have_none() {
        assert_eq!(offset_minutes(KOLKATA_2350, "Asia/Kolkata"), Some(330));
        assert_eq!(
            offset_minutes(NEW_YORK_2350, "America/New_York"),
            Some(-240)
        );
        assert_eq!(offset_minutes(0, "Nowhere/Land"), None);
    }
}
