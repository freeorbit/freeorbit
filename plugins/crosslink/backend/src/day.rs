//! Days are the user's local day, `YYYY-MM-DD`, which the page passes in;
//! the plugin never reads the clock (FREE-TIME).

use freeorbit_plugin_api::PluginError;

/// Refuse anything that is not a calendar day written `YYYY-MM-DD`.
pub(crate) fn check_day(day: &str) -> Result<(), PluginError> {
    if is_day(day) {
        Ok(())
    } else {
        Err(PluginError::Other(format!(
            "`{day}` is not a day, such as 2026-12-16."
        )))
    }
}

fn is_day(day: &str) -> bool {
    let parts: Vec<&str> = day.split('-').collect();
    let [y, m, d] = parts.as_slice() else {
        return false;
    };
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    if !(digits(y, 4) && digits(m, 2) && digits(d, 2)) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (y.parse::<u32>(), m.parse::<u32>(), d.parse::<u32>())
    else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=last).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::is_day;

    #[test]
    fn only_calendar_days_pass() {
        for good in ["2026-12-16", "2028-02-29", "2026-01-01"] {
            assert!(is_day(good), "{good}");
        }
        for bad in [
            "2026-02-29",
            "2026-13-01",
            "2026-12-32",
            "26-12-16",
            "2026-12-1",
            "2026/12/16",
            "",
            "2026-12-16T00",
        ] {
            assert!(!is_day(bad), "{bad}");
        }
    }
}
