//! The spend record: what this app spent on Claude, by the user's local month
//! (APP-44, D-APP-046). It outlives the key, and it is in the app database, so
//! a backup keeps it.

use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use serde::Serialize;
use specta::Type;

use crate::storage::settings;
use crate::CoreError;

/// Where Claude's replies are counted: the app database. Chat and web tasks
/// share it.
#[derive(Clone)]
pub(crate) struct SpendLog(pub(crate) Arc<Mutex<Connection>>);

impl SpendLog {
    /// Add a cost now. A failure here loses no answer, so it is not passed on.
    pub(crate) fn count(&self, micros: u64, estimated: bool) {
        if let Ok(db) = self.0.lock() {
            let _ = add(&db, settings::now_seconds(), micros, estimated);
        }
    }
}

/// One month's spend, as Settings shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MonthSpend {
    /// `2026-11`.
    pub month: String,
    /// In cents, rounded, estimates included.
    pub cents: u32,
    /// The part of `cents` that is an estimate, for a reply cut off with no usage.
    pub estimated_cents: u32,
}

/// Millionths of a dollar as whole cents, rounded half up.
fn cents(micros: i64) -> u32 {
    u32::try_from((micros.max(0) + 5_000) / 10_000).unwrap_or(u32::MAX)
}

/// Add a reply's cost to its month. The test generator also writes its
/// spend record through this (DS-APP-5).
pub fn add(
    db: &Connection,
    at_seconds: u64,
    micros: u64,
    estimated: bool,
) -> Result<(), CoreError> {
    let month = settings::local_month(db, at_seconds)?;
    let estimated_micros = if estimated { micros } else { 0 };
    settings::add_spend(db, &month, micros, estimated_micros)
}

/// Every month with spend, newest first.
pub(crate) fn months(db: &Connection) -> Result<Vec<MonthSpend>, CoreError> {
    Ok(settings::spend_months(db)?
        .into_iter()
        .map(|(month, spent, estimated)| MonthSpend {
            month,
            cents: cents(spent),
            estimated_cents: cents(estimated),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../../../migrations/0001-schema.sql"))
            .unwrap();
        db
    }

    // APP-44.10, APP-44.11: by month, estimates kept apart.
    #[test]
    fn spend_adds_up_by_month_with_estimates_apart() {
        let db = db();
        // Mid-month, so no time zone moves them into another month.
        let november = 1_763_100_000; // 2025-11-14
        let october = november - 30 * 86_400;
        add(&db, november, 45_724, false).unwrap();
        add(&db, november, 30_000, true).unwrap();
        add(&db, october, 1_000, false).unwrap();
        let months = months(&db).unwrap();
        assert_eq!(months.len(), 2);
        assert_eq!(months[0].cents, 8);
        assert_eq!(months[0].estimated_cents, 3);
        assert_eq!(months[1].cents, 0);
        assert!(months[0].month > months[1].month);
    }
}
