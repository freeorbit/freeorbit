# Crosslink: data model

What Crosslink keeps in its `plugin.sqlite`, how it is shaped, and what removes it. CH-97 writes the schema from this as one starting migration (D-APP-084), and later chunks add their tables in numbered migrations before the first release. The code review checks it against this and the [data standards](../../workflow/data-standards.md). Core's file has its own model, in [the app's data model](../../app/data-model.md).

## At a glance

- **Store.** SQLite, `plugins/crosslink/plugin.sqlite` in the data folder, through rusqlite with bundled SQLite, following the data standards and their SQLite part. Every table is `STRICT`.
- **Size.** 13 tables in 5 parts. The largest are `site` and `site_login`, at one row per site and per username: a few hundred for most people, a few thousand at most.
- **Main things kept.** The sources the user ticked and each one's steps, the manager and where codes go, and per site its host, usernames, sources, groups, star, and tasks.
- **Never kept.** A password, a note, a two-factor secret or QR, a passkey, a recovery code, anything made from a password, the export file, or its path (D-APP-189).
- **Who else reads it.** Nobody. Downlink gets only the sites the user hands over, through core (PW-21).
- **Deleting.** Removing a source (PW-02) deletes its rows by cascade, and the sites only it held. Delete data (APP-08) deletes the whole file.
- **Days.** Every date is the user's local day, `YYYY-MM-DD`, which the page passes in, as FREE-TIME says.

## Parts

| Part | What it keeps | Tables | Stories |
| --- | --- | --- | --- |
| Journey | Whether the user has started | journey | APP-09 |
| Choices | The manager and where codes go | choice | PW-03, PW-11 |
| Sources | Each source, its steps, its files, and what it leaves behind | source, source_step, export_file, behind_item | PW-02, PW-05 to PW-10, PW-14 to PW-17 |
| Codes | Accounts in an authenticator that move by hand | code_account | PW-12, PW-13 |
| Sites | Each site, its usernames and sources, its groups, and its tasks | site, site_login, reuse_group, reuse_member, site_task | PW-06, PW-15, PW-18 to PW-23 |

## Journey

### journey

Whether Crosslink's journey has started or finished. Every plugin keeps this one row (APP-09). No row: not started.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key, check (id = 1) | |
| status | text | no | check in ('in-progress', 'finished') | |

## Choices

### choice

The manager and where codes go. One row, written at the first pick.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key, check (id = 1) | |
| manager_id | text | yes | | The shipped manager's id, or 'own'. Null: not picked |
| own_manager_name | text | yes | | Typed for 'own'. Check: present only for 'own' |
| set_up_on | text | yes | day check | The day the user marked the manager set up (PW-04.4). Null: not yet; a new manager clears it. Check: only with a manager |
| codes_to | text | yes | | An authenticator's id, or 'manager'. Null: not picked |
| updated_at | text | no | instant check | |

## Sources

```mermaid
erDiagram
  source ||--o{ source_step : "has reached"
  source ||--o{ export_file : "brought in"
  source ||--o{ behind_item : "leaves behind"
  source ||--o{ code_account : "holds codes for"
```

### source

One place that holds sign-ins (PW-02). `AUTOINCREMENT`, since the page holds its id.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | |
| kind | text | no | check in ('browser', 'phone', 'authenticator') | |
| product | text | no | check (product <> '') | Such as `chrome`, `firefox`, `android`, `authy` |
| name | text | no | check (name <> '') | The user's own, such as "Chrome, work profile" |
| browser_count | integer | yes | check >= 0 | Typed when no file was brought in (PW-08) |
| manager_count | integer | yes | check >= 0 | Typed after the import (PW-08) |
| old_app_count | integer | yes | check >= 0 | Authenticators: accounts the old app shows (PW-12) |
| new_app_count | integer | yes | check >= 0 | Accounts the new app shows after (PW-12) |
| added_on | text | no | day check | |
| updated_at | text | no | instant check | |

### source_step

A step a source has reached, with its status and day. The step's current status is its row; gates are worked out from these on each read.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| source_id | integer | no | foreign key to source, on delete cascade | |
| step | text | no | check in ('exported', 'imported', 'checked', 'passkeys', 'export-deleted', 'codes', 'removed', 'ended') | |
| status | text | no | check_source_step_status | 'done'; passkeys: 'moved', 'none', 'later'; checked: 'match', 'differs'. The check holds each step's set |
| on_day | text | no | day check | |
| manager_id | text | yes | | Imported only: the manager it went into (PW-03) |

Primary key (source_id, step).

### export_file

A file brought in for a source (PW-06, PW-10, PW-23). No path and no content; core holds the path.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | |
| source_id | integer | no | foreign key to source, on delete cascade | |
| file_entry | integer | no | | Core's `approved_file.id` (FREE-FILE) |
| name | text | no | check (name <> '') | The file's name, shown on the delete step |
| shape | text | no | check in ('chromium', 'firefox', 'apple', 'safari-zip') | |
| entries | integer | no | check >= 0 | |
| sites | integer | no | check >= 0 | |
| no_username | integer | no | check >= 0 | |
| no_address | integer | no | check >= 0 | |
| read_on | text | no | day check | |
| deleted_on | text | yes | day check | Null: not deleted yet. The overview puts it first (PW-01) |

### behind_item

What a source's export did not carry, and what the user did with it (PW-14).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| source_id | integer | no | foreign key to source, on delete cascade | |
| item | text | no | check in ('cards', 'addresses', 'wifi', 'shared-groups') | Passkeys are the passkeys step |
| status | text | no | check in ('moved', 'not-needed', 'kept') | |

Primary key (source_id, item).

## Codes

### code_account

An account in an authenticator that moves by hand (PW-12, PW-13).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | |
| source_id | integer | no | foreign key to source, on delete cascade | An authenticator source |
| name | text | no | check (name <> '') | As the old app shows it |
| site_id | integer | yes | foreign key to site, on delete set null | Null: matched no site |
| status | text | no | check in ('to-do', 'added', 'removed') | New app added; old app removed |
| added_on | text | no | day check | |

## Sites

```mermaid
erDiagram
  site ||--o{ site_login : "signed in as"
  site ||--o{ reuse_member : "shares a password in"
  reuse_group ||--o{ reuse_member : "holds"
  site ||--o{ site_task : "has"
```

### site

One address the sign-ins are for, once by host (PW-18, PW-22).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | |
| host | text | no | unique, check (host <> '') | Lowercased, ASCII, no `www.`, default port, scheme, path, or query (D-PW-028); an app's package name |
| name | text | yes | | Typed by the user (PW-15, PW-22). Null: shown by host |
| kind | text | no | check in ('web', 'app', 'http') | 'app': an `android://` entry; 'http': an HTTP sign-in |
| origin | text | no | check in ('export', 'authenticator', 'other-account', 'own') | How it first joined |
| signin_provider | text | yes | check in ('google', 'apple', 'facebook') | PW-15. Null: a password of its own |
| starred | integer | no | check in (0, 1) | |
| state | text | no | check in ('open', 'done', 'skipped') | PW-18 |
| from_removed | integer | no | check in (0, 1) | Kept after its source was removed (PW-02) |
| sent_on | text | yes | day check | Handed to Downlink (PW-21). Null: not sent |
| added_on | text | no | day check | |
| updated_at | text | no | instant check | |

### site_login

A username seen for a site, and the source it was seen in (PW-06, PW-08).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| site_id | integer | no | foreign key to site, on delete cascade | |
| source_id | integer | no | foreign key to source, on delete cascade | |
| username | text | no | | Empty: an entry with no username |

Primary key (site_id, source_id, username).

### reuse_group

A set of sites that shared one password, found in one bring-in (PW-06, PW-23). It holds no part of the password.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | The group number |
| sources | text | no | check (sources <> '') | The source ids read together, sorted, comma-separated; PW-23 replaces only groups with the same set |
| found_on | text | no | day check | |

### reuse_member

A site in a group, and whether its password has been changed (PW-19).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| group_id | integer | no | foreign key to reuse_group, on delete cascade | |
| site_id | integer | no | foreign key to site, on delete cascade | |
| changed | integer | no | check in (0, 1) | |

Primary key (group_id, site_id).

### site_task

A Strengthen task other than a reused password, and its status (PW-15, PW-20, PW-21).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| site_id | integer | no | foreign key to site, on delete cascade | |
| task | text | no | check in ('two-factor', 'passkey', 'close', 'own-password') | |
| status | text | no | check in ('to-do', 'done', 'not-offered') | |
| updated_on | text | no | day check | |

Primary key (site_id, task).

## Indexes

| Query | Index | Hot path |
| --- | --- | --- |
| A source's files, and the cascade | index_export_file_on_source_id, on export_file (source_id) | none |
| Files not yet deleted, for the overview | index_export_file_on_deleted_on, on export_file (deleted_on) where deleted_on is null | Overview |
| A source's code accounts, and the cascade | index_code_account_on_source_id, on code_account (source_id) | none |
| A site's code accounts, for set null | index_code_account_on_site_id, on code_account (site_id) | none |
| A source's logins, when the source goes | index_site_login_on_source_id, on site_login (source_id) | none |
| A site's groups | index_reuse_member_on_site_id, on reuse_member (site_id) | Strengthen list |

The keys of `source_step`, `behind_item`, `site_login`, `reuse_member`, and `site_task` serve their own lookups, and `site.host`'s unique index serves the match by host.

## Sensitive data

- **The user's own.** Usernames in `site_login`, often an email address, and the names the user gave sources and sites.
- **The list of sites.** `site.host` shows where someone banks, gets care, or has an account: treated as the user's own, as Uplink's services are. It stays on this computer and leaves only in a hand-over the user approves, as name and host.
- **Not secret.** Group numbers say that sites shared a password, not what it was.

## Keeping and deleting

- **Kept until the user removes it.** Every row stays until the user removes its source or site, or deletes Crosslink's data (APP-08).
- **Removing a source** deletes its steps, files, items, code accounts, and logins by cascade. In the same transaction, each site no other source holds is deleted, unless it is starred, has a task past To do, or was sent to Downlink; those are kept with `from_removed` set. Groups left with fewer than two sites are deleted.
- **The export file** is never in this file. `export_file` keeps its name and counts until the source goes, so the delete step can say what was deleted and when.

## Migrations

One starting migration, `0001-schema.sql`, in CH-97, with the tables its stories need: journey, choice, source, and source_step. Each later chunk before the first release adds its tables in the next numbered migration. After the first release, DATA-MIGRATE holds in full.
