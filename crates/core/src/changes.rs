//! Tells the app when data changed, so pages refetch then and not on a timer
//! (D-APP-080, D-APP-081). SQLite calls the hooks below inside each write, on
//! the connection doing it: nothing polls. A write's tables are kept only
//! once its transaction commits, and every 150 ms at most the app gets one
//! batch: each plugin that changed, with its tables. A noted change, such as
//! a chat's words, gathers for only 30 ms, so a reply streams (PERF-029).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde::Serialize;

/// How long changes gather before the app hears of them.
const GATHER: Duration = Duration::from_millis(150);

/// How long a batch with a noted change gathers: short enough that a reply's
/// first words reach the panel well inside 100 ms, long enough that a fast
/// model's tokens are a few dozen events a second, not one each (PERF-029).
const NOTE_GATHER: Duration = Duration::from_millis(30);

/// The plugin id the app's own database reports as: jobs, settings, models.
pub const APP: &str = "app";

/// The topic a plugin's chat with the assistant changes under: it is held
/// in memory, so no table names it. The client watches it by this name.
pub const CHAT: &str = "chat";

/// One plugin's changed tables in a batch. `*` means some table: a write
/// SQLite reports without naming it, such as a DELETE of every row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Changed {
    pub plugin: String,
    pub tables: Vec<String>,
}

/// Whoever hears of a batch: the desktop app, which sends it to the window.
pub type Listener = Arc<dyn Fn(Vec<Changed>) + Send + Sync>;

#[derive(Default)]
struct Pending {
    /// Tables committed and not sent yet, by plugin.
    ready: BTreeMap<String, BTreeSet<String>>,
    /// A change was noted, so this batch gathers for `NOTE_GATHER` only.
    noted: bool,
}

/// Which plugins' tables and topics changed, gathered and sent to the
/// listener as one data-changed event at a time (D-APP-081).
#[derive(Default)]
pub struct Changes {
    pending: Mutex<Pending>,
    wake: Condvar,
    listener: Mutex<Option<Listener>>,
}

impl Changes {
    /// A notifier with its sending thread, which ends when the last handle
    /// to the notifier goes.
    pub fn start() -> Arc<Self> {
        let changes = Arc::new(Self::default());
        let weak = Arc::downgrade(&changes);
        // Without it no page hears a change, so failing to start is fatal,
        // as for the job thread (ERR-078).
        std::thread::Builder::new()
            .name("freeorbit-changes".into())
            .spawn(move || send_batches(weak))
            .expect("start the data-changed thread");
        changes
    }

    /// Where each batch goes, such as the app's window; set once at launch.
    pub fn set_listener(&self, listener: Listener) {
        if let Ok(mut slot) = self.listener.lock() {
            *slot = Some(listener);
        }
    }

    /// Watch every write on `conn`, reported as `plugin`. The tables a
    /// transaction writes are kept on the connection itself, so a row
    /// written takes no shared lock, and a table is copied only the first
    /// time (PERF-025); a commit hands them over.
    pub fn watch(self: &Arc<Self>, conn: &mut Connection, plugin: &str) -> rusqlite::Result<()> {
        let open: Arc<Mutex<BTreeSet<String>>> = Arc::default();
        let written = open.clone();
        conn.update_hook(Some(move |_, _: &str, table: &str, _| {
            if let Ok(mut tables) = written.lock() {
                if !tables.contains(table) {
                    tables.insert(table.to_owned());
                }
            }
        }))?;
        let on_commit = Arc::downgrade(self);
        let committed = open.clone();
        let id = plugin.to_owned();
        conn.commit_hook(Some(move || {
            let tables = committed
                .lock()
                .map(|mut tables| std::mem::take(&mut *tables))
                .unwrap_or_default();
            if let Some(changes) = on_commit.upgrade() {
                changes.committed(&id, tables);
            }
            false
        }))?;
        let rolled_back = open;
        conn.rollback_hook(Some(move || {
            if let Ok(mut tables) = rolled_back.lock() {
                tables.clear();
            }
        }))?;
        Ok(())
    }

    /// Note a change that no database write makes, such as a chat's reply.
    pub fn note(&self, plugin: &str, topic: &str) {
        if let Ok(mut pending) = self.pending.lock() {
            pending
                .ready
                .entry(plugin.to_owned())
                .or_default()
                .insert(topic.to_owned());
            pending.noted = true;
        }
        self.wake.notify_one();
    }

    fn committed(&self, plugin: &str, tables: BTreeSet<String>) {
        if let Ok(mut pending) = self.pending.lock() {
            let ready = pending.ready.entry(plugin.to_owned()).or_default();
            if tables.is_empty() {
                ready.insert("*".to_owned());
            } else {
                ready.extend(tables);
            }
        }
        self.wake.notify_one();
    }

    /// Take what is ready to send, after gathering for `GATHER`, or for
    /// `NOTE_GATHER` once a change is noted.
    fn next_batch(&self) -> Option<Vec<Changed>> {
        let pending = self.pending.lock().ok()?;
        let (pending, _) = self
            .wake
            .wait_timeout_while(pending, Duration::from_secs(1), |p| p.ready.is_empty())
            .ok()?;
        if pending.ready.is_empty() {
            return Some(Vec::new());
        }
        let started = Instant::now();
        let mut pending = pending;
        loop {
            let gather = if pending.noted { NOTE_GATHER } else { GATHER };
            let Some(left) = gather
                .checked_sub(started.elapsed())
                .filter(|d| !d.is_zero())
            else {
                break;
            };
            // A note arriving mid-gather wakes this wait, which then ends sooner.
            pending = self.wake.wait_timeout(pending, left).ok()?.0;
        }
        pending.noted = false;
        Some(
            std::mem::take(&mut pending.ready)
                .into_iter()
                .map(|(plugin, tables)| Changed {
                    plugin,
                    tables: tables.into_iter().collect(),
                })
                .collect(),
        )
    }
}

fn send_batches(changes: Weak<Changes>) {
    loop {
        let Some(changes) = changes.upgrade() else {
            return;
        };
        let Some(batch) = changes.next_batch() else {
            return;
        };
        if batch.is_empty() {
            continue;
        }
        let listener = changes.listener.lock().ok().and_then(|slot| slot.clone());
        if let Some(listener) = listener {
            listener(batch);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn heard(changes: &Arc<Changes>) -> mpsc::Receiver<Vec<Changed>> {
        let (send, receive) = mpsc::channel();
        let send = Mutex::new(send);
        changes.set_listener(Arc::new(move |batch| {
            let _ = send.lock().unwrap().send(batch);
        }));
        receive
    }

    fn wait(receive: &mpsc::Receiver<Vec<Changed>>) -> Option<Vec<Changed>> {
        receive.recv_timeout(Duration::from_millis(600)).ok()
    }

    // D-APP-081: a committed write is heard with its table; a read, or a
    // write rolled back, is not, so a page that refetches never loops.
    #[test]
    fn writes_are_heard_once_committed_and_reads_never() {
        let changes = Changes::start();
        let receive = heard(&changes);
        let mut conn = Connection::open_in_memory().unwrap();
        changes.watch(&mut conn, "uplink").unwrap();
        conn.execute_batch("CREATE TABLE note (n INTEGER)").unwrap();
        let _ = wait(&receive);

        conn.execute("INSERT INTO note VALUES (1)", []).unwrap();
        let batch = wait(&receive).expect("a write is heard");
        assert_eq!(
            batch,
            [Changed {
                plugin: "uplink".into(),
                tables: vec!["note".into()]
            }]
        );

        let _: i64 = conn
            .query_row("SELECT count(*) FROM note", [], |r| r.get(0))
            .unwrap();
        assert!(wait(&receive).is_none(), "a read is not a change");

        conn.execute_batch("BEGIN; INSERT INTO note VALUES (2); ROLLBACK;")
            .unwrap();
        assert!(wait(&receive).is_none(), "a rolled-back write is not heard");

        conn.execute("DELETE FROM note", []).unwrap();
        let batch = wait(&receive).expect("a delete of every row is heard");
        assert_eq!(batch[0].plugin, "uplink");
    }

    // PERF-029: a noted change, such as a chat's words, is heard well inside
    // 100 ms, and notes close together are still one batch.
    #[test]
    fn a_note_is_heard_at_once() {
        let changes = Changes::start();
        let receive = heard(&changes);
        let at = Instant::now();
        for _ in 0..20 {
            changes.note("uplink", "chat");
        }
        let batch = wait(&receive).expect("the note is heard");
        let took = at.elapsed();
        assert!(took < Duration::from_millis(80), "{took:?}");
        assert_eq!(batch[0].tables, ["chat"]);
        assert!(wait(&receive).is_none(), "one batch for them all");
    }

    // A write noted after a slow one still waits no longer than a note.
    #[test]
    fn a_note_cuts_a_gathering_write_short() {
        let changes = Changes::start();
        let receive = heard(&changes);
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE a (n INTEGER)").unwrap();
        changes.watch(&mut conn, "uplink").unwrap();
        let at = Instant::now();
        conn.execute("INSERT INTO a VALUES (1)", []).unwrap();
        changes.note("uplink", "chat");
        let batch = wait(&receive).unwrap();
        assert!(
            at.elapsed() < Duration::from_millis(100),
            "{:?}",
            at.elapsed()
        );
        assert_eq!(batch[0].tables, ["a", "chat"]);
    }

    // Many writes inside the gathering time are one batch.
    #[test]
    fn writes_close_together_are_one_batch() {
        let changes = Changes::start();
        let receive = heard(&changes);
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE a (n INTEGER); CREATE TABLE b (n INTEGER)")
            .unwrap();
        changes.watch(&mut conn, "downlink").unwrap();
        for n in 0..50 {
            conn.execute("INSERT INTO a VALUES (?1)", [n]).unwrap();
        }
        conn.execute("INSERT INTO b VALUES (1)", []).unwrap();
        changes.note(APP, CHAT);
        let batch = wait(&receive).unwrap();
        assert_eq!(batch.len(), 2, "{batch:?}");
        assert!(wait(&receive).is_none(), "nothing more");
    }
}
