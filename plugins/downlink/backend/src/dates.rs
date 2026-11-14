//! Calendar dates and the deadline rule (DR-09). A date has no time and no
//! zone: today comes from the page, in the user's own calendar, so a test
//! passes a fixed day and never reads the clock.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use specta::Type;

/// A day in the Gregorian calendar, written `YYYY-MM-DD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Type)]
#[specta(type = String)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadDate(pub String);

impl fmt::Display for BadDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not a date like 2026-11-04", self.0)
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// A date, or None when the day does not exist.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let real = (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && day >= 1
            && day <= days_in_month(year, month);
        real.then_some(Self { year, month, day })
    }

    /// The same day number `months` later, or that month's last day when
    /// it is shorter: 31 January plus one month is 28 or 29 February.
    pub fn add_months(self, months: u32) -> Self {
        let index = self.year * 12 + (self.month as i32 - 1) + months as i32;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
        let day = self.day.min(days_in_month(year, month));
        Self { year, month, day }
    }

    /// Days since 1970-01-01, by Howard Hinnant's civil-day count.
    fn ordinal(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let month = i64::from(self.month);
        let day_of_year =
            (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    fn from_ordinal(days: i64) -> Self {
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let day_of_era = days - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * shifted + 2) / 5 + 1) as u32;
        let month = if shifted < 10 {
            shifted + 3
        } else {
            shifted - 9
        } as u32;
        let year = (year_of_era + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// The date `days` later, or earlier when negative.
    pub fn add_days(self, days: i64) -> Self {
        Self::from_ordinal(self.ordinal() + days)
    }

    /// Days from `self` to `later`, negative when `later` is earlier.
    pub fn days_until(self, later: Date) -> i64 {
        later.ordinal() - self.ordinal()
    }

    /// 0 for Monday up to 6 for Sunday.
    pub fn weekday(self) -> u32 {
        // 1970-01-01 was a Thursday.
        (self.ordinal() + 3).rem_euclid(7) as u32
    }

    /// The next Monday when the date is a Saturday or Sunday, else itself.
    pub fn off_weekend(self) -> Self {
        match self.weekday() {
            5 => self.add_days(2),
            6 => self.add_days(1),
            _ => self,
        }
    }
}

/// When an answer is due: `months` from the day the company got it, the day
/// it got it counting as day one, moved off a weekend (decided 2026-11-04).
pub fn due_date(received: Date, months: u32) -> Date {
    received.add_months(months).off_weekend()
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = BadDate;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bad = || BadDate(text.to_owned());
        let parts: Vec<&str> = text.split('-').collect();
        let [year, month, day] = parts.as_slice() else {
            return Err(bad());
        };
        if year.len() != 4 || month.len() != 2 || day.len() != 2 {
            return Err(bad());
        }
        let number = |part: &str| part.parse::<u32>().map_err(|_| bad());
        Date::new(number(year)? as i32, number(month)?, number(day)?).ok_or_else(bad)
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse()
            .map_err(|err: BadDate| serde::de::Error::custom(err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn due_dates_follow_the_calendar_month_and_leave_the_weekend() {
        // C-DR-172
        // (what the row shows, received, months, due)
        const ROWS: &[(&str, &str, u32, &str)] = &[
            (
                "T1: the day received is day one",
                "2026-04-08",
                1,
                "2026-05-08",
            ),
            (
                "T2: no 31 February; 28 February 2026 is a Saturday",
                "2026-01-31",
                1,
                "2026-03-02",
            ),
            (
                "T3: a leap year's last day of February",
                "2028-01-31",
                1,
                "2028-02-29",
            ),
            ("T4: from a leap day", "2028-02-29", 1, "2028-03-29"),
            (
                "T5: across the year; 31 January 2027 is a Sunday",
                "2026-12-31",
                1,
                "2027-02-01",
            ),
            (
                "T8: a UK bank holiday does not move it",
                "2026-04-25",
                1,
                "2026-05-25",
            ),
        ];
        for (what, received, months, due) in ROWS {
            assert_eq!(due_date(d(received), *months), d(due), "{what}");
        }
    }

    #[test]
    fn a_short_month_takes_its_last_day() {
        assert_eq!(d("2026-01-31").add_months(1), d("2026-02-28"));
    }

    #[test]
    fn the_extension_cap_adds_months_from_the_same_start() {
        // T15: two more months on top of the first.
        assert_eq!(d("2026-01-31").add_months(3), d("2026-04-30"));
    }

    #[test]
    fn weekdays_and_day_counts_match_the_calendar() {
        assert_eq!(d("2026-11-04").weekday(), 2);
        assert_eq!(d("1970-01-01").weekday(), 3);
        assert_eq!(d("2000-02-29").add_days(1), d("2000-03-01"));
        assert_eq!(d("2026-05-14").days_until(d("2026-05-21")), 7);
        assert_eq!(d("2026-05-21").days_until(d("2026-05-14")), -7);
        for text in ["1600-03-01", "1969-12-31", "2100-02-28", "9999-12-31"] {
            assert_eq!(Date::from_ordinal(d(text).ordinal()), d(text));
        }
    }

    #[test]
    fn only_a_real_day_in_the_written_form_parses() {
        for bad in [
            "2026-02-29",
            "2026-13-01",
            "2026-1-01",
            "26-01-01",
            "2026-01-01T00:00",
            "",
        ] {
            assert!(bad.parse::<Date>().is_err(), "{bad}");
        }
        assert_eq!(d("2026-11-04").to_string(), "2026-11-04");
    }
}
