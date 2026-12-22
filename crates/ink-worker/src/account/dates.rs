//! Dates in UTC, without a time-zone library: Unix seconds to the text of
//! the key list, and the PostgreSQL text of the old `api_keys` export to
//! Unix seconds (`cargo xtask import-keys`). The day arithmetic is the
//! civil calendar of Howard Hinnant ("chrono-Compatible Low-Level Date
//! Algorithms").

/// Days since 1970-01-01 of a date of the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The date of a day number of [`days_from_civil`].
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// `2026-12-22 01:41 UTC` for Unix seconds.
pub fn show(seconds: i64) -> String {
    let (days, rest) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        rest / 3600,
        rest % 3600 / 60
    )
}

/// Unix seconds of a PostgreSQL `timestamp` without a zone, read as UTC:
/// `YYYY-MM-DD HH:MM:SS` with an optional fraction (dropped). `None` for
/// any other text or an impossible date.
pub fn parse_utc(text: &str) -> Option<i64> {
    let (date, time) = text.trim().split_once(' ')?;
    let time = time.split_once('.').map_or(time, |(whole, fraction)| {
        if fraction.bytes().all(|b| b.is_ascii_digit()) && !fraction.is_empty() {
            whole
        } else {
            ""
        }
    });
    let number = |part: &str, len: usize| {
        (part.len() == len && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<i64>().ok())
            .flatten()
    };
    let mut d = date.split('-');
    let (year, month, day) = (
        number(d.next()?, 4)?,
        number(d.next()?, 2)?,
        number(d.next()?, 2)?,
    );
    let mut t = time.split(':');
    let (hour, minute, second) = (
        number(t.next()?, 2)?,
        number(t.next()?, 2)?,
        number(t.next()?, 2)?,
    );
    if d.next().is_some() || t.next().is_some() || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let days = days_from_civil(year, month, day);
    // An impossible date (month 13, 31 April) does not come back the same.
    if !(1..=12).contains(&month) || civil_from_days(days) != (year, month, day) {
        return None;
    }
    Some(days * 86_400 + hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_seconds_as_text() {
        assert_eq!(show(0), "1970-01-01 00:00 UTC");
        assert_eq!(show(951_782_400), "2000-02-29 00:00 UTC");
        assert_eq!(show(1_798_000_000), "2026-12-23 04:26 UTC");
    }

    #[test]
    fn postgres_timestamps_are_utc() {
        assert_eq!(parse_utc("1970-01-01 00:00:00"), Some(0));
        assert_eq!(parse_utc("2000-02-29 00:00:00.123456"), Some(951_782_400));
        assert_eq!(parse_utc("2026-12-23 04:26:40"), Some(1_798_000_000));
        for bad in [
            "",
            "2026-12-23",
            "2026-12-23T08:26:40",
            "2026-12-23 08:26:40+00",
            "2026-13-01 00:00:00",
            "2026-04-31 00:00:00",
            "2025-02-29 00:00:00",
            "2026-12-23 24:00:00",
            "2026-12-23 08:26:40.",
            "26-12-23 08:26:40",
        ] {
            assert_eq!(parse_utc(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_two_directions_agree() {
        for seconds in [0, 86_399, 1_000_000_000, 1_766_361_600, 4_102_444_800] {
            let shown = show(seconds);
            let text = format!("{}:00", &shown[..16]);
            assert_eq!(parse_utc(&text), Some(seconds - seconds % 60), "{shown}");
        }
    }
}
