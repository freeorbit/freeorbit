//! The day a mail was sent, in the user's zone (D-GM-106). A Date header is
//! read as an instant and then kept as a day in the zone, so a mail sent late
//! on 31 December in one place falls in the year the user saw it.

use jiff::civil::Date;
use jiff::tz::TimeZone;

/// The user's zone and today, which decide a mail's day and whether its Date
/// is in the future (GM-13).
#[derive(Debug, Clone)]
pub struct Clock {
    pub zone: TimeZone,
    pub today: Date,
}

impl Clock {
    /// The system's zone and the real today, for code with no app day
    /// around it.
    pub fn system() -> Self {
        let zone = TimeZone::system();
        let today = jiff::Timestamp::now()
            .to_zoned_datetime(zone.clone())
            .date();
        Self { zone, today }
    }

    /// The system's zone and the app's today: its fixed day when it has one,
    /// as tests and a debug app's start day set (D-WF-045, 37g).
    pub fn of(ctx: &freeorbit_plugin_api::PluginContext) -> Self {
        let mut clock = Self::system();
        if let Some(day) = ctx.today().and_then(|day| day.parse().ok()) {
            clock.today = day;
        }
        clock
    }

    /// A clock in a named zone on a fixed day, as tests and test states use.
    pub fn fixed(zone: &str, today: &str) -> Option<Self> {
        Some(Self {
            zone: TimeZone::get(zone).ok()?,
            today: today.parse().ok()?,
        })
    }

    /// The app's today as `YYYY-MM-DD`, as dates are kept (MOD-210).
    pub fn today_text(ctx: &freeorbit_plugin_api::PluginContext) -> String {
        Self::of(ctx).today.to_string()
    }

    /// The `YYYY-MM-DD` day a Date header gives, in this zone. None for a
    /// Date that cannot be read.
    pub fn day(&self, value: &str) -> Option<String> {
        self.sent(value).map(|(day, _)| day)
    }

    /// The day a Date header gives, with the second it was sent, so two mails
    /// on one day are ordered by instant (GM-16.17). A Date with no time is
    /// placed at the start of its day here.
    pub fn sent(&self, value: &str) -> Option<(String, i64)> {
        let (day, second) = mail_time(value, &self.zone)?;
        Some((day.to_string(), second))
    }

    /// True when a day from [`Clock::day`] is after today here, so it adds
    /// no year (GM-13.12).
    pub fn is_future(&self, day: &str) -> bool {
        day.parse::<Date>().is_ok_and(|day| day > self.today)
    }
}

/// Years a Date may name. Earlier or later is a broken clock, not a mail.
const YEARS: std::ops::RangeInclusive<i16> = 1970..=2100;

/// An instant as it is kept, ISO 8601 UTC to the second (SQLITE-TIME), from
/// Unix seconds. None for a second out of range.
pub fn instant_text(second: i64) -> Option<String> {
    let at = jiff::Timestamp::from_second(second).ok()?;
    Some(at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string())
}

/// Unix seconds from a kept instant.
pub fn instant_second(text: &str) -> Option<i64> {
    text.parse::<jiff::Timestamp>()
        .ok()
        .map(|at| at.as_second())
}

/// The instant of a check now, as it is kept. With the app's fixed day, as
/// tests and test states set (D-WF-045), it is that day at 09:14 in this
/// zone, so a screen of it reads the same at every run (38s).
pub fn checked_now(ctx: &freeorbit_plugin_api::PluginContext) -> String {
    let fixed = ctx.today().and_then(|day| {
        let day: Date = day.parse().ok()?;
        let at = day
            .at(9, 14, 0, 0)
            .to_zoned_datetime(TimeZone::system())
            .ok()?;
        Some(at.timestamp())
    });
    let at = fixed.unwrap_or_else(jiff::Timestamp::now);
    at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// A kept instant as `YYYY-MM-DD HH:MM` in this zone, as the page shows it.
pub fn local_minute(text: &str, zone: &TimeZone) -> Option<String> {
    let at = text.parse::<jiff::Timestamp>().ok()?;
    Some(
        at.to_zoned_datetime(zone.clone())
            .strftime("%Y-%m-%d %H:%M")
            .to_string(),
    )
}

/// A Date header's day in `zone` and its instant in Unix seconds: the instant
/// when it has one (RFC 5322, or ISO 8601 with an offset), else the day as
/// written, from its start in `zone`. A Date is a stranger's text, so a bad
/// one is none and never a panic (SEC-PARSE).
fn mail_time(value: &str, zone: &TimeZone) -> Option<(Date, i64)> {
    let value = value.trim();
    let instant = jiff::fmt::rfc2822::DateTimeParser::new()
        .parse_zoned_datetime(value)
        .ok()
        .or_else(|| value.parse::<jiff::ZonedDateTime>().ok())
        .or_else(|| {
            value
                .parse::<jiff::Timestamp>()
                .ok()
                .map(|at| at.to_zoned_datetime(TimeZone::UTC))
        });
    if let Some(sent) = instant {
        // The year as the sender wrote it decides whether it is a real date,
        // so 1 January 1970 is one in every zone (GM-13.13).
        let at = sent.timestamp();
        return YEARS
            .contains(&sent.year())
            .then(|| (at.to_zoned_datetime(zone.clone()).date(), at.as_second()));
    }
    let day = written_day(value)?;
    let start = day
        .to_zoned_datetime(zone.clone())
        .ok()?
        .timestamp()
        .as_second();
    Some((day, start))
}

/// The day a Date shows when it has no readable instant, from ISO or
/// RFC 5322 form.
fn written_day(value: &str) -> Option<Date> {
    // On bytes, so a non-ASCII time zone name cannot split a character.
    for window in value.as_bytes().windows(10) {
        if window[4] != b'-' || window[7] != b'-' {
            continue;
        }
        let (Some(year), Some(month), Some(day)) = (
            digits(&window[0..4]),
            digits(&window[5..7]),
            digits(&window[8..10]),
        ) else {
            continue;
        };
        if let Some(date) = date(year, month, day) {
            return Some(date);
        }
    }
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let lower = value.to_ascii_lowercase();
    let (month, pos, len) = MONTHS.iter().enumerate().find_map(|(index, month)| {
        lower
            .find(month)
            .map(|pos| (index as u32 + 1, pos, month.len()))
    })?;
    let day: u32 = value[..pos]
        .split(|c: char| !c.is_ascii_digit())
        .rfind(|part| !part.is_empty())?
        .parse()
        .ok()?;
    let year: u32 = value[pos + len..]
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| part.len() == 4)?
        .parse()
        .ok()?;
    date(year, month, day)
}

/// A calendar day in the years a Date may name.
fn date(year: u32, month: u32, day: u32) -> Option<Date> {
    let year = i16::try_from(year)
        .ok()
        .filter(|year| YEARS.contains(year))?;
    Date::new(year, i8::try_from(month).ok()?, i8::try_from(day).ok()?).ok()
}

/// The number in a run of ASCII digits.
fn digits(bytes: &[u8]) -> Option<u32> {
    bytes.iter().try_fold(0u32, |n, byte| {
        byte.is_ascii_digit()
            .then(|| n * 10 + u32::from(byte - b'0'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sydney() -> Clock {
        Clock::fixed("Australia/Sydney", "2026-11-13").unwrap()
    }

    #[test]
    fn a_date_is_kept_as_its_day_in_my_zone() {
        // Late on New Year's Eve in London is New Year's Day in Sydney.
        let clock = sydney();
        assert_eq!(
            clock.day("Thu, 31 Dec 2009 22:30:00 +0000").as_deref(),
            Some("2010-01-01")
        );
        assert_eq!(
            clock.day("2009-12-31T22:30:00Z").as_deref(),
            Some("2010-01-01")
        );
        assert_eq!(
            clock
                .day("2009-12-31T22:30:00+00:00[Europe/London]")
                .as_deref(),
            Some("2010-01-01")
        );
    }

    #[test]
    fn a_date_with_a_non_ascii_zone_name_does_not_panic() {
        let clock = sydney();
        assert_eq!(
            clock
                .day("Tue, 28 Oct 2026 09:05:00 +0100 (Mitteleuropäische Zeit)")
                .as_deref(),
            Some("2026-10-28")
        );
        assert_eq!(
            clock.day("2026-10-28T09:05:00 (Zeit ä)").as_deref(),
            Some("2026-10-28")
        );
        assert_eq!(clock.day("äääää-ää-äää"), None);
        assert_eq!(
            clock.day("ab12-34-5678 28 Oct 2026").as_deref(),
            Some("2026-10-28")
        );
        assert_eq!(clock.day("31 Feb 2026"), None, "no such day");
    }

    // GM-16.17: two mails on one day in my zone are ordered by instant.
    #[test]
    fn two_mails_on_one_day_are_ordered_by_instant() {
        let clock = sydney();
        let (morning_day, morning) = clock.sent("Mon, 2 Nov 2026 09:00:00 +1100").unwrap();
        let (evening_day, evening) = clock.sent("Mon, 2 Nov 2026 09:30:00 +0000").unwrap();
        assert_eq!(morning_day, "2026-11-02");
        assert_eq!(evening_day, "2026-11-02", "20:30 in Sydney");
        assert!(evening > morning);
        let (_, undated) = clock.sent("2 Nov 2026").unwrap();
        assert!(
            undated <= morning,
            "a day with no time starts at midnight here"
        );
    }

    // GM-13.12, GM-13.13
    #[test]
    fn a_future_date_adds_no_year_and_1970_is_a_real_one() {
        let clock = sydney();
        let past_day = |value: &str| clock.day(value).filter(|day| !clock.is_future(day));
        assert_eq!(
            past_day("Thu, 1 Jan 1970 00:00:00 +0000").as_deref(),
            Some("1970-01-01")
        );
        assert_eq!(
            past_day("Fri, 13 Nov 2026 23:59:00 +1100").as_deref(),
            Some("2026-11-13"),
            "today in Sydney"
        );
        assert_eq!(
            past_day("Fri, 13 Nov 2026 13:30:00 +0000"),
            None,
            "14 November in Sydney, still the 13th in London"
        );
        assert_eq!(past_day("Sat, 1 Jan 2050 00:00:00 +0000"), None);
        assert_eq!(past_day("Mon, 1 Jan 1900 00:00:00 +0000"), None);
    }
}
