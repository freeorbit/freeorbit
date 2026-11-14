//! A mail's date: a local time and its offset, written as an RFC 5322 `Date`
//! header and as the mbox `From ` line's asctime in UTC (R-GM-49).

const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stamp {
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    /// Minutes east of UTC.
    offset: i32,
}

/// Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let month = i64::from(month);
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

impl Stamp {
    pub(crate) fn new(
        year: i64,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        offset: i32,
    ) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            offset,
        }
    }

    /// Seconds since the epoch, for ordering by instant.
    pub(crate) fn epoch(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day) * 86_400
            + i64::from(self.hour) * 3_600
            + i64::from(self.minute) * 60
            - i64::from(self.offset) * 60
    }

    /// `Sun, 04 Oct 2026 01:30:00 +1000`.
    pub(crate) fn header(&self) -> String {
        let days = days_from_civil(self.year, self.month, self.day);
        let sign = if self.offset < 0 { '-' } else { '+' };
        let offset = self.offset.unsigned_abs();
        format!(
            "{}, {:02} {} {} {:02}:{:02}:00 {sign}{:02}{:02}",
            DAYS[days.rem_euclid(7) as usize],
            self.day,
            MONTHS[(self.month - 1) as usize],
            self.year,
            self.hour,
            self.minute,
            offset / 60,
            offset % 60
        )
    }

    /// `Sat Oct  3 15:30:00 2026`, in UTC, for the mbox `From ` line.
    pub(crate) fn asctime(&self) -> String {
        let epoch = self.epoch();
        let days = epoch.div_euclid(86_400);
        let seconds = epoch.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        format!(
            "{} {} {day:>2} {:02}:{:02}:{:02} {year}",
            DAYS[days.rem_euclid(7) as usize],
            MONTHS[(month - 1) as usize],
            seconds / 3_600,
            seconds % 3_600 / 60,
            seconds % 60
        )
    }

    /// The year in Australia/Sydney (R-GM-67). Each new year falls in daylight
    /// time, +1100, so the year is the UTC instant's at that offset.
    pub(crate) fn sydney_year(&self) -> i64 {
        civil_from_days((self.epoch() + 11 * 3_600).div_euclid(86_400)).0
    }

    /// `YYYY-MM-DD` of the local date as written.
    #[cfg(test)]
    pub(crate) fn day(&self) -> String {
        format!("{}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_writes_its_weekday_and_its_utc_line() {
        let dst = Stamp::new(2026, 10, 4, 1, 30, 600);
        assert_eq!(dst.header(), "Sun, 04 Oct 2026 01:30:00 +1000");
        assert_eq!(dst.asctime(), "Sat Oct  3 15:30:00 2026");
        let west = Stamp::new(2026, 10, 3, 11, 30, -240);
        assert_eq!(west.epoch(), dst.epoch());
        assert_eq!(west.header(), "Sat, 03 Oct 2026 11:30:00 -0400");
        assert_eq!(Stamp::new(1970, 1, 1, 0, 0, 0).epoch(), 0);
    }
}
