-- Chunk 38v: Uplink's schema, from docs/plugins/uplink/data-model.md and its
-- parts (D-APP-084, D-GM-170 to D-GM-172). An instant is ISO 8601 UTC text to
-- the second; a day is the user's local day, YYYY-MM-DD (SQLITE-TIME).

-- Journey and provider

CREATE TABLE journey (
    id INTEGER PRIMARY KEY CONSTRAINT check_journey_one_row CHECK (id = 1),
    status TEXT NOT NULL CHECK (status IN ('in-progress', 'finished'))
) STRICT;

CREATE TABLE provider_pick (
    id INTEGER PRIMARY KEY CONSTRAINT check_provider_pick_one_row CHECK (id = 1),
    provider_slug TEXT NOT NULL CHECK (provider_slug <> ''),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE TABLE new_address (
    id INTEGER PRIMARY KEY CONSTRAINT check_new_address_one_row CHECK (id = 1),
    address TEXT NOT NULL CHECK (address <> ''),
    provider_slug TEXT NOT NULL CHECK (provider_slug <> ''),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z')
) STRICT;

-- Archive read

CREATE TABLE takeout_file (
    approved_file_id INTEGER PRIMARY KEY,
    is_known INTEGER NOT NULL DEFAULT 0 CHECK (is_known IN (0, 1)),
    has_mail INTEGER NOT NULL DEFAULT 0 CHECK (has_mail IN (0, 1)),
    has_contacts INTEGER NOT NULL DEFAULT 0 CHECK (has_contacts IN (0, 1)),
    has_calendars INTEGER NOT NULL DEFAULT 0 CHECK (has_calendars IN (0, 1)),
    state TEXT NOT NULL DEFAULT 'chosen'
        CHECK (state IN ('chosen', 'read', 'replace', 'replacing', 'retired')),
    CONSTRAINT check_takeout_file_known
        CHECK (is_known = 1 OR (has_mail = 0 AND has_contacts = 0 AND has_calendars = 0))
) STRICT;

CREATE TABLE takeout_mail_export (
    id INTEGER PRIMARY KEY CONSTRAINT check_takeout_mail_export_one_row CHECK (id = 1),
    export_name TEXT NOT NULL CHECK (export_name <> '')
) STRICT;

CREATE TABLE takeout_refused (
    id INTEGER PRIMARY KEY,
    line TEXT NOT NULL CHECK (line <> '')
) STRICT;

CREATE TABLE takeout_progress (
    id INTEGER PRIMARY KEY CONSTRAINT check_takeout_progress_one_row CHECK (id = 1),
    message_count INTEGER NOT NULL CHECK (message_count >= 0)
) STRICT;

CREATE TABLE takeout_domain (
    domain TEXT NOT NULL PRIMARY KEY
) STRICT;

CREATE TABLE takeout_summary (
    id INTEGER PRIMARY KEY CONSTRAINT check_takeout_summary_one_row CHECK (id = 1),
    message_count INTEGER NOT NULL CHECK (message_count >= 0),
    mailbox_bytes INTEGER NOT NULL CHECK (mailbox_bytes >= 0),
    contact_count INTEGER NOT NULL CHECK (contact_count >= 0),
    calendar_count INTEGER NOT NULL CHECK (calendar_count >= 0),
    service_estimate_count INTEGER NOT NULL CHECK (service_estimate_count >= 0),
    is_mail_missing INTEGER NOT NULL DEFAULT 0 CHECK (is_mail_missing IN (0, 1)),
    is_contacts_missing INTEGER NOT NULL DEFAULT 0 CHECK (is_contacts_missing IN (0, 1)),
    is_calendars_missing INTEGER NOT NULL DEFAULT 0 CHECK (is_calendars_missing IN (0, 1))
) STRICT;

CREATE TABLE takeout_folder_set (
    id INTEGER PRIMARY KEY,
    folder_names TEXT NOT NULL
        CHECK (json_valid(folder_names) AND json_type(folder_names) = 'array'),
    message_count INTEGER NOT NULL CHECK (message_count >= 0),
    CONSTRAINT unique_takeout_folder_set_folder_names UNIQUE (folder_names)
) STRICT;

CREATE TABLE takeout_calendar (
    name TEXT NOT NULL PRIMARY KEY,
    event_count INTEGER NOT NULL CHECK (event_count >= 0)
) STRICT;

CREATE TABLE takeout_filter_file (
    id INTEGER PRIMARY KEY CONSTRAINT check_takeout_filter_file_one_row CHECK (id = 1),
    has_filter_file INTEGER NOT NULL DEFAULT 0 CHECK (has_filter_file IN (0, 1))
) STRICT;

CREATE TABLE takeout_filter (
    id INTEGER PRIMARY KEY,
    criteria TEXT NOT NULL,
    action TEXT NOT NULL,
    is_forwarding INTEGER NOT NULL DEFAULT 0 CHECK (is_forwarding IN (0, 1))
) STRICT;

CREATE TABLE takeout_owner (
    id INTEGER PRIMARY KEY CONSTRAINT check_takeout_owner_one_row CHECK (id = 1),
    address TEXT NOT NULL CHECK (address <> '')
) STRICT;

CREATE TABLE contact (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL DEFAULT ''
) STRICT;

CREATE TABLE contact_email (
    id INTEGER PRIMARY KEY,
    contact_id INTEGER NOT NULL
        CONSTRAINT fk_contact_email_contact_id REFERENCES contact (id) ON DELETE CASCADE,
    email TEXT NOT NULL CHECK (email <> '')
) STRICT;

CREATE INDEX index_contact_email_on_contact_id ON contact_email (contact_id, id);
CREATE INDEX index_contact_email_on_email ON contact_email (email COLLATE NOCASE);

CREATE TABLE extra_archive (
    id INTEGER PRIMARY KEY CONSTRAINT check_extra_archive_one_row CHECK (id = 1)
) STRICT;

-- Gmail over IMAP

CREATE TABLE gmail_imap_account (
    id INTEGER PRIMARY KEY CONSTRAINT check_gmail_imap_account_one_row CHECK (id = 1),
    username TEXT NOT NULL CHECK (username <> '')
) STRICT;

CREATE TABLE gmail_imap_folder (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK (name <> ''),
    message_count INTEGER NOT NULL CHECK (message_count >= 0),
    CONSTRAINT unique_gmail_imap_folder_name UNIQUE (name)
) STRICT;

CREATE TABLE gmail_imap_message (
    message_id TEXT NOT NULL PRIMARY KEY,
    labels TEXT NOT NULL CHECK (json_valid(labels) AND json_type(labels) = 'array')
) STRICT;

-- Checklist

CREATE TABLE scan_progress (
    id INTEGER PRIMARY KEY CONSTRAINT check_scan_progress_one_row CHECK (id = 1),
    message_count INTEGER NOT NULL CHECK (message_count >= 0),
    is_finished INTEGER NOT NULL DEFAULT 0 CHECK (is_finished IN (0, 1))
) STRICT;

CREATE TABLE service (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    organization TEXT NOT NULL CHECK (organization <> ''),
    added_name TEXT,
    proposal_state TEXT CHECK (proposal_state IN ('pending', 'accepted', 'dismissed')),
    status TEXT NOT NULL DEFAULT 'todo'
        CHECK (status IN ('todo', 'done', 'skipped', 'delete-account', 'unsubscribe')),
    category TEXT,
    position INTEGER CHECK (position >= 0),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (created_at LIKE '____-__-__T__:__:__Z'),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT unique_service_organization UNIQUE (organization),
    CONSTRAINT check_service_added
        CHECK ((added_name IS NOT NULL) = (organization LIKE 'added:%'))
) STRICT;

CREATE TABLE service_scan (
    service_id INTEGER NOT NULL PRIMARY KEY
        CONSTRAINT fk_service_scan_service_id REFERENCES service (id) ON DELETE CASCADE,
    source TEXT NOT NULL CHECK (source IN ('archive', 'watch')),
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 200),
    name_rank INTEGER NOT NULL CHECK (name_rank >= 0),
    message_count INTEGER NOT NULL CHECK (message_count >= 0),
    first_on TEXT CHECK (first_on LIKE '____-__-__'),
    last_on TEXT CHECK (last_on LIKE '____-__-__'),
    unsubscribe_url TEXT,
    unsubscribe_on TEXT CHECK (unsubscribe_on LIKE '____-__-__'),
    unsubscribe_at TEXT CHECK (unsubscribe_at LIKE '____-__-__T__:__:__Z'),
    is_unsubscribe_off_site INTEGER NOT NULL DEFAULT 0
        CHECK (is_unsubscribe_off_site IN (0, 1)),
    CONSTRAINT check_service_scan_unsubscribe CHECK (
        (unsubscribe_url IS NULL) = (unsubscribe_on IS NULL)
        AND (unsubscribe_url IS NOT NULL OR (unsubscribe_at IS NULL AND is_unsubscribe_off_site = 0))
    )
) STRICT;

CREATE TABLE service_domain (
    service_id INTEGER NOT NULL
        CONSTRAINT fk_service_domain_service_id
        REFERENCES service_scan (service_id) ON DELETE CASCADE,
    domain TEXT NOT NULL CHECK (domain <> ''),
    PRIMARY KEY (service_id, domain)
) STRICT;

CREATE TABLE service_address (
    service_id INTEGER NOT NULL
        CONSTRAINT fk_service_address_service_id
        REFERENCES service_scan (service_id) ON DELETE CASCADE,
    address TEXT NOT NULL CHECK (address <> ''),
    PRIMARY KEY (service_id, address)
) STRICT;

CREATE TABLE service_kind (
    service_id INTEGER NOT NULL
        CONSTRAINT fk_service_kind_service_id
        REFERENCES service_scan (service_id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN (
        'signup', 'welcome', 'verify', 'security', 'receipt', 'invoice', 'statement',
        'order', 'shipping', 'subscription', 'newsletter', 'wrote'
    )),
    PRIMARY KEY (service_id, kind)
) STRICT;

CREATE TABLE category_rank (
    category TEXT NOT NULL PRIMARY KEY,
    position INTEGER NOT NULL CHECK (position >= 0),
    CONSTRAINT unique_category_rank_position UNIQUE (position)
) STRICT;

CREATE TABLE own_task (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    service_id INTEGER NOT NULL
        CONSTRAINT fk_own_task_service_id REFERENCES service (id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 300),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT unique_own_task_service_id_name UNIQUE (service_id, name COLLATE NOCASE)
) STRICT;

CREATE TABLE own_guide (
    id INTEGER PRIMARY KEY,
    service_id INTEGER NOT NULL
        CONSTRAINT fk_own_guide_service_id REFERENCES service (id) ON DELETE CASCADE,
    task TEXT CHECK (task IN ('change-email', 'other-emails', 'unsubscribe', 'delete-account')),
    own_task_id INTEGER
        CONSTRAINT fk_own_guide_own_task_id REFERENCES own_task (id) ON DELETE CASCADE,
    guide TEXT NOT NULL CHECK (json_valid(guide) AND json_type(guide) = 'object'),
    ours_fingerprint TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT check_own_guide_task CHECK ((task IS NULL) <> (own_task_id IS NULL)),
    CONSTRAINT unique_own_guide_service_id_task UNIQUE (service_id, task),
    CONSTRAINT unique_own_guide_own_task_id UNIQUE (own_task_id)
) STRICT;

-- Guides

CREATE TABLE guide_run (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL CHECK (kind IN ('find', 'check')),
    started_on TEXT NOT NULL CHECK (started_on LIKE '____-__-__'),
    cap_cents INTEGER NOT NULL CHECK (cap_cents BETWEEN 10 AND 10000),
    spent_microdollars INTEGER NOT NULL DEFAULT 0 CHECK (spent_microdollars >= 0),
    state TEXT NOT NULL
        CHECK (state IN ('running', 'finished', 'at-cap', 'stopped', 'refused')),
    refusal_text TEXT,
    is_stop_asked INTEGER NOT NULL DEFAULT 0 CHECK (is_stop_asked IN (0, 1)),
    is_seen INTEGER NOT NULL DEFAULT 0 CHECK (is_seen IN (0, 1)),
    CONSTRAINT check_guide_run_refusal CHECK (refusal_text IS NULL OR state = 'refused')
) STRICT;

CREATE TABLE guide_run_service (
    guide_run_id INTEGER NOT NULL
        CONSTRAINT fk_guide_run_service_guide_run_id
        REFERENCES guide_run (id) ON DELETE CASCADE,
    service_id INTEGER NOT NULL
        CONSTRAINT fk_guide_run_service_service_id REFERENCES service (id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK (position >= 0),
    state TEXT NOT NULL
        CHECK (state IN ('waiting', 'searching', 'done', 'left-out', 'failed')),
    reason TEXT,
    estimate_cents INTEGER NOT NULL CHECK (estimate_cents >= 0),
    cost_microdollars INTEGER NOT NULL DEFAULT 0 CHECK (cost_microdollars >= 0),
    PRIMARY KEY (guide_run_id, service_id)
) STRICT;

CREATE INDEX index_guide_run_service_on_service_id ON guide_run_service (service_id);

CREATE TABLE found_guide (
    id INTEGER PRIMARY KEY,
    service_id INTEGER NOT NULL
        CONSTRAINT fk_found_guide_service_id REFERENCES service (id) ON DELETE CASCADE,
    task TEXT CHECK (task IN ('change-email', 'other-emails', 'unsubscribe', 'delete-account')),
    own_task_id INTEGER
        CONSTRAINT fk_found_guide_own_task_id REFERENCES own_task (id) ON DELETE CASCADE,
    guide_run_id INTEGER NOT NULL
        CONSTRAINT fk_found_guide_guide_run_id REFERENCES guide_run (id) ON DELETE CASCADE,
    guide TEXT NOT NULL CHECK (json_valid(guide) AND json_type(guide) = 'object'),
    found_on TEXT NOT NULL CHECK (found_on LIKE '____-__-__'),
    checked_on TEXT CHECK (checked_on LIKE '____-__-__'),
    CONSTRAINT check_found_guide_task CHECK ((task IS NULL) <> (own_task_id IS NULL)),
    CONSTRAINT unique_found_guide_service_id_task UNIQUE (service_id, task),
    CONSTRAINT unique_found_guide_own_task_id UNIQUE (own_task_id)
) STRICT;

CREATE INDEX index_found_guide_on_guide_run_id ON found_guide (guide_run_id);

CREATE TABLE checked_guide (
    service_id INTEGER NOT NULL
        CONSTRAINT fk_checked_guide_service_id REFERENCES service (id) ON DELETE CASCADE,
    task TEXT NOT NULL
        CHECK (task IN ('change-email', 'other-emails', 'unsubscribe', 'delete-account')),
    checked_on TEXT NOT NULL CHECK (checked_on LIKE '____-__-__'),
    sources TEXT NOT NULL CHECK (json_valid(sources) AND json_type(sources) = 'array'),
    PRIMARY KEY (service_id, task)
) STRICT;

CREATE TABLE guide_flag (
    service_id INTEGER NOT NULL
        CONSTRAINT fk_guide_flag_service_id REFERENCES service (id) ON DELETE CASCADE,
    task TEXT NOT NULL
        CHECK (task IN ('change-email', 'other-emails', 'unsubscribe', 'delete-account')),
    flagged_guide TEXT NOT NULL CHECK (flagged_guide IN ('ours', 'found')),
    reason TEXT CHECK (length(reason) <= 500),
    flagged_on TEXT NOT NULL CHECK (flagged_on LIKE '____-__-__'),
    PRIMARY KEY (service_id, task)
) STRICT;

CREATE TABLE guide_tick (
    service_id INTEGER NOT NULL PRIMARY KEY
        CONSTRAINT fk_guide_tick_service_id REFERENCES service (id) ON DELETE CASCADE,
    is_ticked INTEGER NOT NULL DEFAULT 0 CHECK (is_ticked IN (0, 1))
) STRICT;

CREATE TABLE guide_check_tick (
    service_id INTEGER NOT NULL PRIMARY KEY
        CONSTRAINT fk_guide_check_tick_service_id REFERENCES service (id) ON DELETE CASCADE,
    is_ticked INTEGER NOT NULL DEFAULT 0 CHECK (is_ticked IN (0, 1))
) STRICT;

CREATE TABLE guide_delete_ask (
    service_id INTEGER NOT NULL PRIMARY KEY
        CONSTRAINT fk_guide_delete_ask_service_id REFERENCES service (id) ON DELETE CASCADE
) STRICT;

-- Move

CREATE TABLE move_choice (
    kind TEXT NOT NULL CHECK (kind IN ('folder', 'calendar')),
    name TEXT NOT NULL CHECK (name <> ''),
    is_included INTEGER NOT NULL DEFAULT 1 CHECK (is_included IN (0, 1)),
    PRIMARY KEY (kind, name)
) STRICT;

CREATE TABLE move_item (
    item TEXT NOT NULL PRIMARY KEY CHECK (item IN ('mail', 'contacts', 'calendar')),
    state TEXT NOT NULL CHECK (state IN ('saved', 'imported', 'skipped')),
    saved_count INTEGER NOT NULL CHECK (saved_count >= 0),
    provider_slug TEXT
) STRICT;

CREATE TABLE move_mail_progress (
    id INTEGER PRIMARY KEY CONSTRAINT check_move_mail_progress_one_row CHECK (id = 1),
    seen_count INTEGER NOT NULL CHECK (seen_count >= 0),
    written_count INTEGER NOT NULL CHECK (written_count >= 0),
    file_bytes INTEGER NOT NULL CHECK (file_bytes >= 0)
) STRICT;

CREATE TABLE move_check (
    item TEXT NOT NULL PRIMARY KEY CHECK (item IN ('mail', 'contacts', 'calendar')),
    typed_count INTEGER CHECK (typed_count >= 0),
    is_difference_accepted INTEGER NOT NULL DEFAULT 0 CHECK (is_difference_accepted IN (0, 1))
) STRICT;

CREATE TABLE imap_account (
    id INTEGER PRIMARY KEY CONSTRAINT check_imap_account_one_row CHECK (id = 1),
    username TEXT NOT NULL CHECK (username <> ''),
    provider_slug TEXT
) STRICT;

CREATE TABLE imap_folder (
    gmail_folder TEXT NOT NULL PRIMARY KEY,
    dest_folder TEXT NOT NULL DEFAULT '',
    is_new_folder INTEGER NOT NULL DEFAULT 0 CHECK (is_new_folder IN (0, 1)),
    state TEXT NOT NULL CHECK (state IN ('pending', 'copying', 'copied', 'failed', 'left-out')),
    copied_count INTEGER NOT NULL DEFAULT 0 CHECK (copied_count >= 0),
    turned_away_count INTEGER NOT NULL DEFAULT 0 CHECK (turned_away_count >= 0),
    note TEXT NOT NULL DEFAULT '',
    server_count INTEGER CHECK (server_count >= 0),
    is_difference_accepted INTEGER NOT NULL DEFAULT 0 CHECK (is_difference_accepted IN (0, 1))
) STRICT;

CREATE TABLE imap_progress (
    id INTEGER PRIMARY KEY CONSTRAINT check_imap_progress_one_row CHECK (id = 1),
    seen_count INTEGER NOT NULL CHECK (seen_count >= 0)
) STRICT;

CREATE TABLE review_mark (
    kind TEXT NOT NULL CHECK (kind IN ('filter', 'label')),
    name TEXT NOT NULL CHECK (name <> ''),
    mark TEXT NOT NULL CHECK (mark IN ('recreate', 'ignore')),
    PRIMARY KEY (kind, name)
) STRICT;

CREATE TABLE forward_state (
    id INTEGER PRIMARY KEY CONSTRAINT check_forward_state_one_row CHECK (id = 1),
    is_address_added INTEGER NOT NULL DEFAULT 0 CHECK (is_address_added IN (0, 1)),
    is_confirmed INTEGER NOT NULL DEFAULT 0 CHECK (is_confirmed IN (0, 1)),
    is_turned_on INTEGER NOT NULL DEFAULT 0 CHECK (is_turned_on IN (0, 1)),
    is_copy_kept INTEGER NOT NULL DEFAULT 0 CHECK (is_copy_kept IN (0, 1))
) STRICT;

-- Tell

CREATE TABLE tell_pick (
    email TEXT NOT NULL PRIMARY KEY CHECK (email = lower(email) AND email <> '')
) STRICT;

CREATE TABLE tell_message (
    id INTEGER PRIMARY KEY CONSTRAINT check_tell_message_one_row CHECK (id = 1),
    subject TEXT NOT NULL,
    body TEXT NOT NULL,
    is_drafted INTEGER NOT NULL DEFAULT 0 CHECK (is_drafted IN (0, 1)),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE TABLE tell_result (
    email TEXT NOT NULL PRIMARY KEY CHECK (email = lower(email) AND email <> ''),
    name TEXT NOT NULL DEFAULT '',
    state TEXT NOT NULL CHECK (state IN ('sent', 'failed', 'told')),
    failure TEXT NOT NULL DEFAULT '',
    CONSTRAINT check_tell_result_failure CHECK (failure = '' OR state = 'failed')
) STRICT;

CREATE TABLE tell_done (
    id INTEGER PRIMARY KEY CONSTRAINT check_tell_done_one_row CHECK (id = 1),
    is_nobody_told INTEGER NOT NULL DEFAULT 0 CHECK (is_nobody_told IN (0, 1))
) STRICT;

-- Finish

CREATE TABLE watch_state (
    id INTEGER PRIMARY KEY CONSTRAINT check_watch_state_one_row CHECK (id = 1),
    is_stopped INTEGER NOT NULL DEFAULT 0 CHECK (is_stopped IN (0, 1)),
    checked_at TEXT CHECK (checked_at LIKE '____-__-__T__:__:__Z'),
    forwarded_count INTEGER NOT NULL DEFAULT 0 CHECK (forwarded_count >= 0),
    problem TEXT CHECK (problem IN ('refused', 'unreachable')),
    archive_read_on TEXT CHECK (archive_read_on LIKE '____-__-__'),
    inbox_uid_validity INTEGER,
    inbox_last_uid INTEGER,
    CONSTRAINT check_watch_state_inbox
        CHECK ((inbox_uid_validity IS NULL) = (inbox_last_uid IS NULL))
) STRICT;

CREATE TABLE finish_backup (
    id INTEGER PRIMARY KEY CONSTRAINT check_finish_backup_one_row CHECK (id = 1),
    state TEXT NOT NULL CHECK (state IN ('done', 'skipped')),
    set_on TEXT NOT NULL CHECK (set_on LIKE '____-__-__')
) STRICT;

CREATE TABLE finish_retire (
    id INTEGER PRIMARY KEY CONSTRAINT check_finish_retire_one_row CHECK (id = 1),
    choice TEXT NOT NULL CHECK (choice IN ('dormant', 'deleted')),
    set_on TEXT NOT NULL CHECK (set_on LIKE '____-__-__')
) STRICT;

-- updated_at on each change (DATA-TIME)

CREATE TRIGGER trigger_provider_pick_updated_at AFTER UPDATE ON provider_pick
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE provider_pick SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_new_address_updated_at AFTER UPDATE ON new_address
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE new_address SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_service_updated_at AFTER UPDATE ON service
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE service SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_own_task_updated_at AFTER UPDATE ON own_task
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE own_task SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_own_guide_updated_at AFTER UPDATE ON own_guide
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE own_guide SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_tell_message_updated_at AFTER UPDATE ON tell_message
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE tell_message SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;
