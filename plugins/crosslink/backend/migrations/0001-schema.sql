-- CH-97: Crosslink's starting schema, from docs/plugins/crosslink/data-model.md
-- (D-APP-084). Later chunks before the first release add their tables in the
-- next numbered migration. An instant is ISO 8601 UTC text to the second; a
-- day is the user's local day, YYYY-MM-DD, as the page passes it (SQLITE-TIME).

-- Journey: the one row plugin-api's journey status reads and writes (APP-09)

CREATE TABLE journey (
    id INTEGER PRIMARY KEY CONSTRAINT check_journey_one_row CHECK (id = 1),
    status TEXT NOT NULL CHECK (status IN ('in-progress', 'finished'))
) STRICT;

-- Choices: the manager, its set-up, and where codes go (PW-03, PW-04, PW-11)

CREATE TABLE choice (
    id INTEGER PRIMARY KEY CONSTRAINT check_choice_one_row CHECK (id = 1),
    manager_id TEXT CHECK (manager_id <> ''),
    own_manager_name TEXT CHECK (own_manager_name <> ''),
    set_up_on TEXT CHECK (set_up_on LIKE '____-__-__'),
    codes_to TEXT CHECK (codes_to <> ''),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z'),
    CONSTRAINT check_choice_own_name CHECK ((manager_id = 'own') = (own_manager_name IS NOT NULL)),
    CONSTRAINT check_choice_set_up_needs_manager CHECK (set_up_on IS NULL OR manager_id IS NOT NULL)
) STRICT;

-- Sources: each place that holds sign-ins, and the steps it has reached (PW-02)

CREATE TABLE source (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL CHECK (kind IN ('browser', 'phone', 'authenticator')),
    product TEXT NOT NULL CHECK (product <> ''),
    name TEXT NOT NULL CHECK (name <> ''),
    browser_count INTEGER CHECK (browser_count >= 0),
    manager_count INTEGER CHECK (manager_count >= 0),
    old_app_count INTEGER CHECK (old_app_count >= 0),
    new_app_count INTEGER CHECK (new_app_count >= 0),
    added_on TEXT NOT NULL CHECK (added_on LIKE '____-__-__'),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        CHECK (updated_at LIKE '____-__-__T__:__:__Z')
) STRICT;

CREATE TABLE source_step (
    source_id INTEGER NOT NULL
        CONSTRAINT fk_source_step_source_id REFERENCES source (id) ON DELETE CASCADE,
    step TEXT NOT NULL CHECK (step IN ('exported', 'imported', 'checked', 'passkeys', 'export-deleted', 'codes', 'removed', 'ended')),
    status TEXT NOT NULL,
    on_day TEXT NOT NULL CHECK (on_day LIKE '____-__-__'),
    manager_id TEXT CHECK (manager_id <> ''),
    CONSTRAINT pk_source_step PRIMARY KEY (source_id, step),
    CONSTRAINT check_source_step_manager CHECK (step = 'imported' OR manager_id IS NULL),
    -- Each step's own statuses (data-model.md, DATA-012).
    CONSTRAINT check_source_step_status CHECK (
        (step = 'passkeys' AND status IN ('moved', 'none', 'later'))
        OR (step = 'checked' AND status IN ('match', 'differs'))
        OR (step NOT IN ('passkeys', 'checked') AND status = 'done')
    )
) STRICT;
