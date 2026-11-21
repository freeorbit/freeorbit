-- Chunk 38u: Downlink's schema, from docs/plugins/downlink/data-model.md
-- (D-APP-084, D-DR-067). An instant is ISO 8601 UTC text to the second; a
-- day is the user's local day, YYYY-MM-DD, as the page passes it (SQLITE-TIME).

-- Journey: the one row plugin-api's journey status reads and writes (APP-09)

CREATE TABLE journey (
    id INTEGER PRIMARY KEY CONSTRAINT check_journey_one_row CHECK (id = 1),
    status TEXT NOT NULL CHECK (status IN ('in-progress', 'finished'))
) STRICT;

-- Residence

CREATE TABLE residence (
    id INTEGER PRIMARY KEY CONSTRAINT check_residence_one_row CHECK (id = 1),
    country_code TEXT NOT NULL CHECK (country_code <> ''),
    state_code TEXT,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z')
) STRICT;

-- Companies

CREATE TABLE company (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL CHECK (name <> ''),
    email TEXT,
    form_address TEXT,
    postal_address TEXT,
    origin TEXT NOT NULL CHECK (origin IN ('list', 'own', 'uplink')),
    list_slug TEXT,
    list_checked_on TEXT CHECK (list_checked_on LIKE '____-__-__'),
    reference TEXT,
    added_on TEXT NOT NULL CHECK (added_on LIKE '____-__-__'),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT check_company_list_slug CHECK (origin <> 'list' OR list_slug IS NOT NULL)
) STRICT;

CREATE UNIQUE INDEX unique_company_list_slug ON company (list_slug) WHERE list_slug IS NOT NULL;

CREATE TABLE company_domain (
    id INTEGER PRIMARY KEY,
    company_id INTEGER NOT NULL
        CONSTRAINT fk_company_domain_company_id REFERENCES company (id) ON DELETE CASCADE,
    domain TEXT NOT NULL CHECK (domain <> ''),
    CONSTRAINT unique_company_domain_company_id_domain UNIQUE (company_id, domain)
) STRICT;

CREATE TABLE skipped_company (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('domain', 'name')),
    value TEXT NOT NULL CHECK (value <> ''),
    CONSTRAINT unique_skipped_company_kind_value UNIQUE (kind, value)
) STRICT;

CREATE TABLE last_handover (
    id INTEGER PRIMARY KEY CONSTRAINT check_last_handover_one_row CHECK (id = 1),
    received_on TEXT NOT NULL CHECK (received_on LIKE '____-__-__'),
    sent_count INTEGER NOT NULL CHECK (sent_count >= 0),
    added_count INTEGER NOT NULL CHECK (added_count >= 0),
    already_count INTEGER NOT NULL CHECK (already_count >= 0)
) STRICT;

CREATE TABLE test_company_list (
    id INTEGER PRIMARY KEY CONSTRAINT check_test_company_list_one_row CHECK (id = 1),
    toml TEXT NOT NULL
) STRICT;

-- Requests

CREATE TABLE request (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id INTEGER NOT NULL
        CONSTRAINT fk_request_company_id REFERENCES company (id) ON DELETE CASCADE,
    correction TEXT NOT NULL DEFAULT '',
    law_code TEXT,
    country_code TEXT NOT NULL CHECK (country_code <> ''),
    state_code TEXT,
    letter TEXT,
    is_edited INTEGER NOT NULL DEFAULT 0 CHECK (is_edited IN (0, 1)),
    moved_from_law TEXT,
    is_moved INTEGER NOT NULL DEFAULT 0 CHECK (is_moved IN (0, 1)),
    sent_on TEXT CHECK (sent_on LIKE '____-__-__'),
    sent_by TEXT CHECK (sent_by IN ('email', 'form', 'post')),
    sent_to TEXT,
    received_on TEXT CHECK (received_on LIKE '____-__-__'),
    check_on TEXT CHECK (check_on LIKE '____-__-__'),
    id_reply_draft TEXT,
    complaint_draft TEXT,
    created_on TEXT NOT NULL CHECK (created_on LIKE '____-__-__'),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT check_request_moved CHECK (is_moved = 1 OR moved_from_law IS NULL),
    CONSTRAINT check_request_sent CHECK ((sent_on IS NULL) = (sent_by IS NULL)),
    CONSTRAINT check_request_received
        CHECK (received_on IS NULL OR (sent_on IS NOT NULL AND received_on >= sent_on))
) STRICT;

CREATE INDEX index_request_on_company_id ON request (company_id);

CREATE TABLE request_right (
    request_id INTEGER NOT NULL
        CONSTRAINT fk_request_right_request_id REFERENCES request (id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('access', 'erasure', 'objection', 'correction')),
    PRIMARY KEY (request_id, kind)
) STRICT;

CREATE TABLE request_event (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    request_id INTEGER NOT NULL
        CONSTRAINT fk_request_event_request_id REFERENCES request (id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN (
        'acknowledged', 'id-asked', 'proof-sent', 'id-reply-sent', 'extended', 'answered',
        'refused', 'reminder-sent', 'complaint-sent', 'regulator-replied', 'closed',
        'reopened', 'undone'
    )),
    happened_on TEXT NOT NULL CHECK (happened_on LIKE '____-__-__'),
    note TEXT NOT NULL DEFAULT '',
    reference TEXT,
    extended_to_on TEXT CHECK (extended_to_on LIKE '____-__-__'),
    answered_ticks TEXT
        CHECK (json_valid(answered_ticks) AND json_type(answered_ticks) = 'array'),
    refusal_reason TEXT,
    outcome TEXT CHECK (outcome IN ('done', 'given-up')),
    undone_event_id INTEGER
        CONSTRAINT fk_request_event_undone_event_id REFERENCES request_event (id) ON DELETE CASCADE,
    letter TEXT,
    CONSTRAINT check_request_event_reference
        CHECK (reference IS NULL OR kind IN ('acknowledged', 'complaint-sent')),
    CONSTRAINT check_request_event_extended
        CHECK (extended_to_on IS NULL OR kind = 'extended'),
    CONSTRAINT check_request_event_answered
        CHECK (answered_ticks IS NULL OR kind = 'answered'),
    CONSTRAINT check_request_event_refused
        CHECK (refusal_reason IS NULL OR kind = 'refused'),
    CONSTRAINT check_request_event_outcome CHECK ((outcome IS NOT NULL) = (kind = 'closed')),
    CONSTRAINT check_request_event_undone
        CHECK ((undone_event_id IS NOT NULL) = (kind = 'undone')),
    CONSTRAINT check_request_event_letter
        CHECK (letter IS NULL OR kind IN ('reminder-sent', 'complaint-sent'))
) STRICT;

CREATE INDEX index_request_event_on_request_id ON request_event (request_id, id);
CREATE INDEX index_request_event_on_undone_event_id ON request_event (undone_event_id);

CREATE TABLE company_detail (
    company_id INTEGER NOT NULL PRIMARY KEY
        CONSTRAINT fk_company_detail_company_id REFERENCES company (id) ON DELETE CASCADE,
    holder_name TEXT NOT NULL DEFAULT '',
    account TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z')
) STRICT;

-- updated_at on each change (DATA-TIME)

CREATE TRIGGER trigger_residence_updated_at AFTER UPDATE ON residence
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE residence SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_company_updated_at AFTER UPDATE ON company
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE company SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_request_updated_at AFTER UPDATE ON request
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE request SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

CREATE TRIGGER trigger_company_detail_updated_at AFTER UPDATE ON company_detail
    WHEN new.updated_at IS old.updated_at
BEGIN
    UPDATE company_detail SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
        WHERE company_id = new.company_id;
END;
