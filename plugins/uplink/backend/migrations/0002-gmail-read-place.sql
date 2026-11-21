-- Chunk 38s: a Gmail read keeps what it has read and where, page by page, so
-- a pause costs one page and a resume reads past it by UID (PERF-038,
-- PERF-055, docs/plugins/uplink/data-model/gmail-imap.md). The rows read so
-- far wait apart from gmail_imap_message, which the scan and the copy read,
-- until the read finishes (ERR-083). Cannot be undone without losing a read
-- under way; reading again rebuilds it.

CREATE TABLE gmail_imap_read (
    message_id TEXT NOT NULL PRIMARY KEY,
    labels TEXT NOT NULL CHECK (json_valid(labels) AND json_type(labels) = 'array'),
    is_read INTEGER NOT NULL DEFAULT 0 CHECK (is_read IN (0, 1)),
    size_bytes INTEGER NOT NULL DEFAULT 0 CHECK (size_bytes >= 0),
    from_domain TEXT
) STRICT;

CREATE TABLE gmail_imap_progress (
    id INTEGER PRIMARY KEY CONSTRAINT check_gmail_imap_progress_one_row CHECK (id = 1),
    folder_name TEXT NOT NULL CHECK (folder_name <> ''),
    uid_validity INTEGER NOT NULL CHECK (uid_validity >= 0),
    last_uid INTEGER NOT NULL CHECK (last_uid >= 0),
    next_number INTEGER NOT NULL CHECK (next_number >= 1),
    message_count INTEGER NOT NULL CHECK (message_count >= 0),
    folder_message_count INTEGER NOT NULL CHECK (folder_message_count >= 0),
    CONSTRAINT check_gmail_imap_progress_counts CHECK (folder_message_count <= message_count)
) STRICT;
