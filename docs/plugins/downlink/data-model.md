# Downlink: data model

What Downlink keeps in its `plugin.sqlite`, how it is shaped, and what removes it. Chunk 38u rebuilds the schema from this, as one starting migration (D-APP-084), and the code review checks it against this and the [data standards](../../workflow/data-standards.md). Core's file has its own model, in [the app's data model](../../app/data-model.md).

## At a glance

- **Store.** SQLite, `plugins/downlink/plugin.sqlite` in the data folder, through rusqlite with bundled SQLite, following the data standards and their SQLite part. Every table is `STRICT`.
- **Size.** 11 tables in 4 parts. The largest is `request_event`, at a few events per request; a heavy user has a few hundred companies and requests.
- **Main things kept.** Where the user lives, their companies with each one's contact and domains, the companies they removed, and each request with its letter and what happened to it.
- **Who else reads it.** Nobody. Uplink hands services over through core and never reads this file, and Downlink never reads Uplink's (DR-05).
- **Deleting.** Removing a company or a request (DR-17) deletes its rows, and every row under them by cascade. Delete data (APP-08) deletes the whole file.
- **Exceptions.** `test_company_list` holds a test company list that only a debug build reads (D-DR-060). Days, such as `sent_on`, are the user's local day, which the page passes in, as FREE-TIME says; nothing here needs the time of day.

## Parts

| Part | What it keeps | Tables | Stories |
| --- | --- | --- | --- |
| Journey | Whether the user has started, for the app's journeys | journey | APP-09 |
| Residence | Where the user lives, which picks the law | residence | DR-02 |
| Companies | The user's companies, the ones they removed, and the last hand-over from Uplink | company, company_domain, skipped_company, last_handover, test_company_list | DR-03 to DR-05, DR-17 |
| Requests | Each request, its letter, what happened to it, and the details each company knows the user by | request, request_right, request_event, company_detail | DR-06 to DR-16, DR-18 |

## Journey

### journey

Whether Downlink's journey has started or finished. Every plugin keeps this one row in its own file, and the plugin API reads and writes it (APP-09). No row: not started.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key, check (id = 1) | |
| status | text | no | check in ('in-progress', 'finished') | |

## Residence

### residence

Where the user lives, as they last said. One row, `id integer primary key check (id = 1)`, written when they first choose.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key, check (id = 1) | |
| country_code | text | no | check (country_code <> '') | The laws list's country code |
| state_code | text | yes | | Null: the country has no states in the list, or none was picked |
| updated_at | text | no | instant check | |

## Companies

```mermaid
erDiagram
  company ||--o{ company_domain : "known by"
  company ||--o| company_detail : "knows the user as"
  company ||--o{ request : "asked"
```

### company

A company on the user's list: picked from the shipped list (DR-03), added by hand (DR-04), or handed over from Uplink (DR-05). `AUTOINCREMENT`, since the page holds its id.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | |
| name | text | no | check (name <> '') | |
| email | text | yes | | Null: no email address |
| form_address | text | yes | | The web form's address. Null: no form |
| postal_address | text | yes | | Null: no postal address |
| origin | text | no | check in ('list', 'own', 'uplink') | |
| list_slug | text | yes | unique where not null | The shipped list's entry it takes its contact from; an own or Uplink company that matched one has it too (DR-04, DR-05). Null: matched none. Check: 'list' has one |
| list_checked_on | text | yes | day check | When the matched list entry was last checked. Null: matched no list entry |
| reference | text | yes | | The company's reference for the user, from its acknowledgement or the user's details (DR-07, DR-10). Null: none given |
| added_on | text | no | day check | |
| updated_at | text | no | instant check | |

### company_domain

The registered domains a company is known by, in the order found, so a later hand-over or a removed company matches it (DR-04, DR-05, D-DR-053). A child table, since the app matches on it (D-APP-085).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | Keeps the order found |
| company_id | integer | no | foreign key to company, on delete cascade | |
| domain | text | no | check (domain <> '') | The registered domain, such as `example.com` |

Unique on (company_id, domain).

### skipped_company

A company the user removed, by its domain or, when it had none, its folded name, so a hand-over does not bring it back (DR-17, D-DR-053). Rows are only added.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | |
| kind | text | no | check in ('domain', 'name') | |
| value | text | no | check (value <> '') | A registered domain, or a folded name |

Unique on (kind, value).

### last_handover

What the last hand-over from Uplink brought, for the note on Companies (DR-05). One row, replaced at each hand-over (D-DR-067).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key, check (id = 1) | |
| received_on | text | no | day check | |
| sent_count | integer | no | check >= 0 | Services Uplink sent |
| added_count | integer | no | check >= 0 | Companies added from them |
| already_count | integer | no | check >= 0 | Already on the list |

### test_company_list

A company list the test data loads in a debug build, such as a v2 that arrived (D-DR-060). A release build refuses to write it and never reads it. One row.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key, check (id = 1) | |
| toml | text | no | | The list, as the shipped file's TOML |

## Requests

```mermaid
erDiagram
  request ||--o{ request_right : "asks for"
  request ||--o{ request_event : "what happened"
  request_event |o--o| request_event : undoes
```

### request

One letter to one company, from choosing what to ask to closing it. `AUTOINCREMENT`, since the page holds its id.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | |
| company_id | integer | no | foreign key to company, on delete cascade | |
| correction | text | no | default '' | What to correct, for a correction (DR-06) |
| law_code | text | yes | | The law's code in the shipped laws list. Null: kept by hand, with no law |
| country_code | text | no | check (country_code <> '') | Where the user lived when it was made |
| state_code | text | yes | | As residence |
| letter | text | yes | | What the letter holds, by state:<br>• is_edited: the user's own words<br>• not edited and not sent: as saved for post (D-DR-085)<br>• sent_on set: the letter as sent<br>• Null: made from the template each time |
| is_edited | integer | no | default 0 | The user edited the letter |
| moved_from_law | text | yes | | The law an edited, unsent letter was written under before the user moved. Null: no note to show, or written by hand when is_moved |
| is_moved | integer | no | default 0 | The user moved under an edited, unsent letter (DR-02). Check: moved_from_law only when is_moved |
| sent_on | text | yes | day check | Null: not sent yet |
| sent_by | text | yes | check in ('email', 'form', 'post') | Check: set exactly when sent_on is |
| sent_to | text | yes | | The address it went to, kept so a later contact edit leaves it (DR-04) |
| received_on | text | yes | day check | The day the company got it, when the user gave one (DR-09). Check: only once sent, and not before sent_on |
| check_on | text | yes | day check | When to check again after an erasure was closed as done (DR-15) |
| id_reply_draft | text | yes | | The ID reply as the user edited it (DR-11). Null: none |
| complaint_draft | text | yes | | The complaint as the user edited it (DR-13). Null: none |
| created_on | text | no | day check | |
| updated_at | text | no | instant check | |

### request_right

What a request asks for, one row per right (DR-06). A child table, since the app keeps one open request of each right per company (D-APP-085, DR-14).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| request_id | integer | no | foreign key to request, on delete cascade | |
| kind | text | no | check in ('access', 'erasure', 'objection', 'correction') | The right asked for |

Primary key (request_id, kind).

### request_event

Something the company did, or the user did in reply, after the letter went (DR-10 to DR-14). Each kind has its own column for what it carries, held by checks (D-DR-067). Rows are only added: Undone adds a row that names the one it takes back.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | |
| request_id | integer | no | foreign key to request, on delete cascade | |
| kind | text | no | check in the 13 kinds | acknowledged, id-asked, proof-sent, id-reply-sent, extended, answered, refused, reminder-sent, complaint-sent, regulator-replied, closed, reopened, undone |
| happened_on | text | no | day check | |
| note | text | no | default '' | |
| reference | text | yes | only on acknowledged, complaint-sent | The company's or the regulator's reference |
| extended_to_on | text | yes | day check; only on extended | The company's new due day |
| answered_ticks | text | yes | json array check; only on answered | The numbers of the items that came |
| refusal_reason | text | yes | only on refused | |
| outcome | text | yes | check in ('done', 'given-up'); set exactly on closed | |
| undone_event_id | integer | yes | foreign key to request_event, on delete cascade; set exactly on undone | The event taken back. Its kind is read from that row |
| letter | text | yes | only on reminder-sent, complaint-sent | The letter as sent (DR-13) |

### company_detail

The details a company knows the user by, offered again for the next letter to another company (DR-07).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| company_id | integer | no | primary key, foreign key to company, on delete cascade | |
| holder_name | text | no | default '' | The name the user's account there is under |
| account | text | no | default '' | The account, such as an email address or a number |
| updated_at | text | no | instant check | The newest is offered first |

## Indexes

| Query | Index | Hot path |
| --- | --- | --- |
| A company's requests, and the cascade when it goes | index_request_on_company_id, on request (company_id) | none |
| A request's events, in order, and the cascade | index_request_event_on_request_id, on request_event (request_id, id) | none |
| The event an undo names, and the cascade | index_request_event_on_undone_event_id, on request_event (undone_event_id) | none |
| A company by its list entry | unique_company_list_slug, on company (list_slug) where not null | none |

The keys of `company_domain`, `request_right`, and `skipped_company` serve their own lookups.

## Sensitive data

- **The user's own.** `residence`, `company_detail`, the correction text, letters, and drafts in `request`, and each event's note and letter.
- **Identifiers for the user.** `company.reference` and `request_event.reference`: a company's or a regulator's reference for the user's account or case. They are treated as the user's own. They stay in this file on the user's computer and leave only in the letters the user sends and the export they ask for (DR-16).
- **Not personal.** Company names, contacts, and domains, which are public.

## Keeping and deleting

- **Kept until the user removes it.** Every row stays until the user removes its company or request (DR-17), or deletes Downlink's data (APP-08).
- **Removing a company** deletes its domains, its details, and its requests with their rights and events, by cascade, and adds its domains or name to `skipped_company`.
- **`skipped_company`** grows by one row per removed company and is never pruned: a few hundred short rows at most, and it is what keeps a removed company away.

## Migrations

One starting migration, `0001-schema.sql`, made before the first release (D-APP-084). After it, DATA-MIGRATE holds in full.
