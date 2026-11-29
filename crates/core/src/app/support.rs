//! The yearly support card (APP-47, D-APP-104, D-APP-148): whether it is due,
//! decided on this computer from the app's own settings. Nothing is sent or
//! checked online to decide it.

use rusqlite::Connection;
use serde::Serialize;
use specta::Type;

use crate::error::CoreError;
use crate::storage::settings::{self, get_flag, get_instant, now_seconds, set_flag, set_instant};
use crate::Core;

/// The first card waits this long after the first run.
pub const FIRST_WAIT: u64 = 30 * 86_400;
/// After Not now, the card waits this long.
pub const YEAR: u64 = 365 * 86_400;

/// What the sidebar card and About's Support group show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SupportState {
    /// The card shows now.
    pub due: bool,
    /// Ask once a year, on for a new install.
    pub notice_on: bool,
    /// The user said they gave, so the card never shows.
    pub given: bool,
}

/// The rule, apart from the store so it can be tested at any time: on, not
/// given, 30 days past the first run, a job finished, and a year past Not now.
pub fn is_due(
    now: u64,
    first_run: Option<u64>,
    first_job_done: Option<u64>,
    last_not_now: Option<u64>,
    on: bool,
    given: bool,
) -> bool {
    let Some(first_run) = first_run else {
        return false;
    };
    on && !given
        && first_job_done.is_some()
        && now >= first_run.saturating_add(FIRST_WAIT)
        && last_not_now.is_none_or(|last| now >= last.saturating_add(YEAR))
}

/// The card's state now, from the store.
pub fn read(conn: &Connection, now: u64) -> Result<SupportState, CoreError> {
    let on = get_flag(conn, settings::SUPPORT_NOTICE_ON)?;
    let given = get_flag(conn, settings::SUPPORT_GIVEN)?;
    Ok(SupportState {
        due: is_due(
            now,
            get_instant(conn, settings::FIRST_RUN)?,
            get_instant(conn, settings::FIRST_JOB_DONE)?,
            get_instant(conn, settings::SUPPORT_NOT_NOW)?,
            on,
            given,
        ),
        notice_on: on,
        given,
    })
}

/// Stamp an instant once: the first run, or the first finished job.
pub(crate) fn stamp_once(
    conn: &Connection,
    setting: settings::Setting,
    now: u64,
) -> Result<(), CoreError> {
    if get_instant(conn, setting)?.is_none() {
        settings::set_instant(conn, setting, now)?;
    }
    Ok(())
}

impl Core {
    /// Whether the yearly support card shows now, and its two choices (APP-47).
    /// Decided here, from the app's own settings; nothing is sent.
    pub fn support_state(&self) -> Result<SupportState, CoreError> {
        read(&*self.app_db()?, now_seconds())
    }

    /// Not now: the card waits a year (APP-47.4).
    pub fn support_not_now(&self) -> Result<SupportState, CoreError> {
        let db = self.app_db()?;
        set_instant(&db, settings::SUPPORT_NOT_NOW, now_seconds())?;
        read(&db, now_seconds())
    }

    /// I already gave, or its Undo (APP-47.5).
    pub fn set_support_given(&self, given: bool) -> Result<SupportState, CoreError> {
        let db = self.app_db()?;
        set_flag(&db, settings::SUPPORT_GIVEN, given)?;
        read(&db, now_seconds())
    }

    /// Ask once a year, on or off (APP-47.6).
    pub fn set_support_ask_yearly(&self, on: bool) -> Result<SupportState, CoreError> {
        let db = self.app_db()?;
        set_flag(&db, settings::SUPPORT_NOTICE_ON, on)?;
        read(&db, now_seconds())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400;
    const START: u64 = 1_790_000_000;

    #[test]
    fn the_card_is_due_only_when_every_part_of_the_rule_holds() {
        // APP-47.3 to .6. APP-47.7: the rule reads only the app's own settings
        // and the clock, so deciding it sends nothing anywhere.
        let (run, job) = (Some(START), Some(START + 2 * DAY));
        let later = START + 60 * DAY;
        struct Row {
            shows: &'static str,
            now: u64,
            first_run: Option<u64>,
            first_job: Option<u64>,
            not_now: Option<u64>,
            on: bool,
            given: bool,
            due: bool,
        }
        let base = Row {
            shows: "",
            now: START + 31 * DAY,
            first_run: run,
            first_job: job,
            not_now: None,
            on: true,
            given: false,
            due: true,
        };
        let rows = [
            Row {
                shows: "a month and a finished job",
                ..base
            },
            Row {
                shows: "before 30 days",
                now: START + 29 * DAY,
                due: false,
                ..base
            },
            Row {
                shows: "no job finished yet",
                first_job: None,
                due: false,
                ..base
            },
            Row {
                shows: "no first run",
                first_run: None,
                due: false,
                ..base
            },
            Row {
                shows: "within a year of Not now",
                now: later + 364 * DAY,
                not_now: Some(later),
                due: false,
                ..base
            },
            Row {
                shows: "a year after Not now",
                now: later + 365 * DAY,
                not_now: Some(later),
                ..base
            },
            Row {
                shows: "given",
                given: true,
                due: false,
                ..base
            },
            Row {
                shows: "turned off",
                on: false,
                due: false,
                ..base
            },
        ];
        for row in rows {
            let got = is_due(
                row.now,
                row.first_run,
                row.first_job,
                row.not_now,
                row.on,
                row.given,
            );
            assert_eq!(got, row.due, "{}", row.shows);
        }
    }
}
