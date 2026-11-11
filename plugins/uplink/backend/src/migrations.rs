//! This plugin's tables, in order. A released migration never changes; a
//! change is a new one at the end, and the test below holds that.

use freeorbit_plugin_api::Migration;

pub(crate) const MIGRATIONS: &[Migration] = &[
    "CREATE TABLE journey (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        status TEXT NOT NULL
    );",
    "CREATE TABLE provider_choice (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        privacy TEXT NOT NULL,
        price TEXT NOT NULL,
        domain TEXT NOT NULL,
        encryption TEXT NOT NULL,
        storage TEXT NOT NULL,
        provider_id TEXT
    );",
    "CREATE TABLE provider_pick (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        provider_id TEXT NOT NULL
    );
    INSERT INTO provider_pick (id, provider_id)
        SELECT 1, provider_id FROM provider_choice WHERE provider_id IS NOT NULL;
    DROP TABLE provider_choice;",
    "CREATE TABLE takeout_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL
    );
    CREATE TABLE takeout_domain (
        domain TEXT PRIMARY KEY
    );
    CREATE TABLE takeout_summary (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL,
        mailbox_bytes INTEGER NOT NULL,
        contacts INTEGER NOT NULL,
        calendars INTEGER NOT NULL,
        service_estimate INTEGER NOT NULL,
        missing TEXT NOT NULL
    );",
    "CREATE TABLE scan_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        messages INTEGER NOT NULL,
        finished INTEGER NOT NULL
    );
    CREATE TABLE found_service (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        name_rank INTEGER NOT NULL,
        count INTEGER NOT NULL,
        earliest TEXT,
        latest TEXT,
        kinds TEXT NOT NULL
    );",
    "ALTER TABLE found_service ADD COLUMN domains TEXT NOT NULL DEFAULT '';
    ALTER TABLE found_service ADD COLUMN addresses TEXT NOT NULL DEFAULT '';
    CREATE TABLE service_placement (
        organization TEXT PRIMARY KEY,
        category TEXT NOT NULL
    );
    CREATE TABLE category_rank (
        category TEXT PRIMARY KEY,
        position INTEGER NOT NULL
    );
    CREATE TABLE service_rank (
        organization TEXT PRIMARY KEY,
        position INTEGER NOT NULL
    );",
    "CREATE TABLE service_status (
        organization TEXT PRIMARY KEY,
        status TEXT NOT NULL
    );",
    "CREATE TABLE added_service (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL
    );",
    "CREATE TABLE own_guide (
        organization TEXT PRIMARY KEY,
        guide TEXT NOT NULL,
        ours_fingerprint TEXT NOT NULL
    );",
    "CREATE TABLE new_address (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        address TEXT NOT NULL,
        provider_id TEXT NOT NULL
    );",
    "CREATE TABLE takeout_folder_set (
        folders TEXT PRIMARY KEY,
        messages INTEGER NOT NULL
    );
    CREATE TABLE takeout_calendar (
        name TEXT PRIMARY KEY,
        events INTEGER NOT NULL
    );
    CREATE TABLE move_choice (
        kind TEXT NOT NULL,
        name TEXT NOT NULL,
        included INTEGER NOT NULL,
        PRIMARY KEY (kind, name)
    );
    CREATE TABLE move_item (
        item TEXT PRIMARY KEY,
        state TEXT NOT NULL,
        saved INTEGER NOT NULL
    );
    CREATE TABLE move_mail_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        seen INTEGER NOT NULL,
        written INTEGER NOT NULL,
        bytes INTEGER NOT NULL
    );
    CREATE TABLE move_check (
        item TEXT PRIMARY KEY,
        typed INTEGER,
        accepted INTEGER NOT NULL
    );",
    "ALTER TABLE move_item ADD COLUMN provider_id TEXT;",
    "CREATE TABLE imap_account (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        user TEXT NOT NULL
    );
    CREATE TABLE imap_folder (
        gmail TEXT PRIMARY KEY,
        dest TEXT NOT NULL,
        new_folder INTEGER NOT NULL,
        state TEXT NOT NULL,
        copied INTEGER NOT NULL,
        turned_away INTEGER NOT NULL,
        message TEXT NOT NULL,
        counted INTEGER,
        accepted INTEGER NOT NULL
    );
    CREATE TABLE imap_progress (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        seen INTEGER NOT NULL
    );",
    "CREATE TABLE takeout_filter_file (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        present INTEGER NOT NULL
    );
    CREATE TABLE takeout_filter (
        n INTEGER PRIMARY KEY,
        criteria TEXT NOT NULL,
        action TEXT NOT NULL,
        forwards INTEGER NOT NULL
    );
    CREATE TABLE review_mark (
        kind TEXT NOT NULL,
        key TEXT NOT NULL,
        mark TEXT NOT NULL,
        PRIMARY KEY (kind, key)
    );
    CREATE TABLE forward_state (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        added INTEGER NOT NULL,
        confirmed INTEGER NOT NULL,
        turned_on INTEGER NOT NULL,
        keep_copy INTEGER NOT NULL
    );",
    "CREATE TABLE takeout_owner (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        address TEXT NOT NULL
    );
    CREATE TABLE contact (
        n INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        emails TEXT NOT NULL
    );
    CREATE TABLE tell_pick (
        email TEXT PRIMARY KEY
    );
    CREATE TABLE tell_message (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        subject TEXT NOT NULL,
        body TEXT NOT NULL
    );
    CREATE TABLE tell_result (
        email TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        state TEXT NOT NULL,
        message TEXT NOT NULL
    );
    CREATE TABLE tell_done (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        nobody INTEGER NOT NULL
    );",
    "CREATE TABLE watch_proposal (
        organization TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        count INTEGER NOT NULL,
        earliest TEXT,
        latest TEXT,
        kinds TEXT NOT NULL,
        domains TEXT NOT NULL,
        addresses TEXT NOT NULL,
        state TEXT NOT NULL
    );
    CREATE TABLE watch_state (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        stopped INTEGER NOT NULL,
        checked TEXT,
        forwarded INTEGER NOT NULL,
        problem TEXT,
        archive_read TEXT
    );
    CREATE TABLE finish_backup (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        state TEXT NOT NULL,
        day TEXT NOT NULL
    );
    CREATE TABLE finish_retire (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        choice TEXT NOT NULL,
        day TEXT NOT NULL
    );",
    "CREATE TABLE gmail_imap_account (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        user TEXT NOT NULL
    );
    CREATE TABLE gmail_imap_folder (
        n INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        count INTEGER NOT NULL
    );
    CREATE TABLE gmail_imap_message (
        id TEXT PRIMARY KEY,
        labels TEXT NOT NULL
    );
    CREATE TABLE archive_extras (
        id INTEGER PRIMARY KEY CHECK (id = 1)
    );",
    "ALTER TABLE tell_message ADD COLUMN drafted INTEGER NOT NULL DEFAULT 0;",
    // Chunk 34: an own guide per task tab, and tasks the user added (GM-31).
    "CREATE TABLE own_guide_task (
        organization TEXT NOT NULL,
        task TEXT NOT NULL,
        guide TEXT NOT NULL,
        ours_fingerprint TEXT NOT NULL,
        PRIMARY KEY (organization, task)
    );
    INSERT INTO own_guide_task (organization, task, guide, ours_fingerprint)
        SELECT organization, 'change-email', guide, ours_fingerprint FROM own_guide;
    DROP TABLE own_guide;
    ALTER TABLE own_guide_task RENAME TO own_guide;
    CREATE TABLE own_task (
        organization TEXT NOT NULL,
        id TEXT NOT NULL,
        name TEXT NOT NULL,
        position INTEGER NOT NULL,
        PRIMARY KEY (organization, id)
    );",
    // Chunk 35: the unsubscribe link from the newest mail that has one (GM-16).
    "ALTER TABLE found_service ADD COLUMN unsubscribe TEXT;
    ALTER TABLE found_service ADD COLUMN unsubscribe_date TEXT;",
];

#[cfg(test)]
mod released_migrations {
    /// One fingerprint per migration already in someone's database. A
    /// migration is never edited, removed, or moved once listed here: a new
    /// one goes at the end of the list, and its fingerprint is added here.
    const RELEASED: &[&str] = &[
        "4c440bff398cd5b4",
        "c26a63679fe572e4",
        "ae9c11ddc849c8da",
        "f3d13c49eaf48947",
        "9e56e169a8dcb2f4",
        "a27dfa51a6dbf8b9",
        "1e7b28be27909813",
        "42011cbd64f5f4be",
        "f9185306b59a516d",
        "6fb62927fdf0aa19",
        "bccec26daa67d8f1",
        "a870cf7199d61e6a",
        "4d88e3a6824d198c",
        "2760f6bb023aa6e6",
        "91dbdf6cce8c4db6",
        "cf373bb71e5be671",
        "fe948456abad6389",
        "8513b136174b0f25",
        "16de6f259bcb8f85",
        // Chunk 35: the unsubscribe link from the newest mail (GM-16).
        "b3c6dd59aba583de",
    ];

    #[test]
    fn released_migrations_are_unchanged_and_in_order() {
        freeorbit_plugin_api::assert_released_migrations(super::MIGRATIONS, RELEASED);
    }
}
