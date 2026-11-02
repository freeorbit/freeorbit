//! Days as `YYYY-MM-DD`, the shape a service file's checked date has.

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: u64 = 86_400;

/// Today in UTC.
pub fn today() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    day_from_epoch_days(seconds / SECONDS_PER_DAY)
}

/// The civil date of a count of days since 1970-01-01, from Howard Hinnant's
/// `civil_from_days`. The crate has no date library, and this is its one use.
fn day_from_epoch_days(days: u64) -> String {
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let of_era = shifted % 146_097;
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Whether a day is more than 12 months before `today`. Both are `YYYY-MM-DD`,
/// which sorts as text.
pub fn older_than_a_year(day: &str, today: &str) -> bool {
    let Some((year, rest)) = today.split_once('-') else {
        return false;
    };
    let Ok(year) = year.parse::<u32>() else {
        return false;
    };
    day < format!("{:04}-{rest}", year.saturating_sub(1)).as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_since_the_epoch_land_on_their_dates() {
        assert_eq!(day_from_epoch_days(0), "1970-01-01");
        assert_eq!(day_from_epoch_days(11_016), "2000-02-29");
        assert_eq!(day_from_epoch_days(20_760), "2026-11-03");
    }

    #[test]
    fn the_age_limit_is_twelve_months_to_the_day() {
        assert!(!older_than_a_year("2025-11-03", "2026-11-03"));
        assert!(older_than_a_year("2025-11-02", "2026-11-03"));
    }
}
