# Uplink data model: Checklist

Each service on the checklist, what the scan or the mailbox watch saw of it, and what the user set on it: status, category, place, and their own tasks and guides (GM-13 to GM-18, GM-21, GM-31, GM-32). Also the assistant's category suggestions (GM-42) and which rows are one company (GM-43).

`service` is the root of the model: every per-service table, here and in [Guides](guides.md), cascades from it (D-GM-170, D-GM-171). Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/services/store/`.

```mermaid
erDiagram
  service ||--o| service_scan : "seen as"
  service_scan ||--o{ service_domain : "sent from"
  service_scan ||--o{ service_address : "sent by"
  service_scan ||--o{ service_kind : "kinds of mail"
  service ||--o{ own_task : "user's tabs"
  service ||--o{ own_guide : "user's guides"
  own_task ||--o| own_guide : "guide for"
  service ||--o| category_suggestion : "assistant's answer"
  service ||--o| suggest_run_service : "sent by the run"
  service ||--o{ service : "merged into"
```

The Guides part's tables also hang from `service`; [guides.md](guides.md) draws them.

## service

One checklist row, or a sender the scan or the watch saw that is not shown. Kept across a rescan, so what the user set stays (GM-17, GM-18).

- **A scanned row** is keyed by the organization's domain, and has scan facts from the archive.
- **An added row** is keyed `added:` and the name in lower case (GM-32). A domain has no colon, so the two never meet.
- **A watch proposal** has a proposal state, and scan facts from the watch (GM-21).
- **Shown on the checklist:** an added row; an accepted proposal; a row whose scan facts have two or more messages or a kind of mail. The rest are kept for what the user set, and so the watch does not propose a sender the archive had.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | Held by running guide runs, so never given again. Added rows show in id order, the order added |
| organization | text | no | unique_service_organization, check (organization <> '') | The page's key for the row |
| added_name | text | yes | | The name as the user typed it. Check `check_service_added`: set exactly when organization starts `added:` |
| proposal_state | text | yes | check in ('pending', 'accepted', 'dismissed') | Null: not a watch proposal. An accepted one stays accepted |
| status | text | no | default 'todo', check in ('todo', 'done', 'skipped', 'delete-account', 'unsubscribe') | GM-17 |
| category | text | yes | | A category id, such as `finance`, that the user moved it to. Null: the catalog's, or the suggested one (GM-14) |
| position | integer | yes | check >= 0 | Its place inside its category, once the user reordered. Null: the suggested order (GM-15) |
| merged_into_id | integer | yes | foreign key `fk_service_merged_into_id` to service, on delete set null; check `check_service_merged_into_id` (merged_into_id <> id); index_service_on_merged_into_id | The lead: the part of the same company with more mail (GM-43, D-GM-202).<br>• The checklist shows the lead with this row folded in<br>• Set by each finished scan, cleared when the rule no longer gives it<br>• Null: a row of its own. Migrations 0005 and 0006 |
| is_kept_apart | integer | no | default 0; check in (0, 1) | The user split it: never joined again by a rescan, and never pruned while the scan is cleared (GM-43.4). Migration 0005 |
| created_at | text | no | instant check | |
| updated_at | text | no | instant check | |

## service_scan

What mail from a service showed: its best name, how much, when, and its newest unsubscribe link. One row a service at most. A rescan deletes the archive's rows, with their children by cascade, and writes them again; the watch writes its own (D-GM-171).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | primary key, foreign key to service, on delete cascade | |
| source | text | no | check in ('archive', 'watch') | Who saw it. The archive's scan replaces the watch's for the same service |
| name | text | no | check length 1 to 200 | The best display name seen |
| name_rank | integer | no | check >= 0 | How good that name is; a higher one replaces it |
| message_count | integer | no | check >= 0 | |
| first_on | text | yes | day check | Null: no message had a Date header |
| last_on | text | yes | day check | As first_on |
| unsubscribe_url | text | yes | | The newest List-Unsubscribe link (GM-16). Null: none seen |
| unsubscribe_on | text | yes | day check | That mail's day |
| unsubscribe_at | text | yes | instant check | That mail's instant, so the newest wins (GM-16.17). Null: the mail had no Date header |
| is_unsubscribe_off_site | integer | no | default 0 | The link is off the service's site (GM-16.17) |

Check `check_service_scan_unsubscribe`: unsubscribe_on is set exactly when unsubscribe_url is, and unsubscribe_at and is_unsubscribe_off_site only then.

## service_domain

A sending domain seen for a service. A child table, since the guide and the hand-over match on it (D-APP-085).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | foreign key to service_scan, on delete cascade | |
| domain | text | no | check (domain <> '') | |

Primary key (service_id, domain).

## service_address

A service address that wrote to the user. A child table, as service_domain.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | foreign key to service_scan, on delete cascade | |
| address | text | no | check (address <> '') | |

Primary key (service_id, address).

## service_kind

A kind of mail seen from a service, such as an invoice. A child table, since the checklist shows a row by it and the catalog's category matches on it.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | foreign key to service_scan, on delete cascade | |
| kind | text | no | check in ('signup', 'welcome', 'verify', 'security', 'receipt', 'invoice', 'statement', 'order', 'shipping', 'subscription', 'newsletter', 'wrote', 'wrote-team') | `wrote-team`: the user wrote to a role address such as `support@` (D-GM-201). Migration 0004 widens the check |

Primary key (service_id, kind).

## category_rank

The user's order of the categories (GM-15). No rows: the suggested order.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| category | text | no | primary key | A category id |
| position | integer | no | unique, check >= 0 | |

## category_suggestion

The assistant's answer for one service (GM-42, D-GM-203). Written whole by a Suggest categories run; deleted with its service.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | primary key, foreign key to service, on delete cascade | |
| category | text | no | check in the eight category ids, never unsorted (D-GM-211) | Shown, marked, while not confirmed and neither our list nor the user placed it |
| account | text | no | check in ('yes', 'no', 'unsure') | A yes counts as an account kind in the score (GM-15.9) |
| suggested_on | text | no | day check | |
| is_confirmed | integer | no | default 0, check in (0, 1) | Confirm also writes `service.category`, so the category is the user's (GM-14.11) |

Migration 0007. A service with a suggestion is kept when its scan is cleared, as one the user set is.

## suggest_run_service

The services one Suggest categories run may send: the ones its confirmation listed, with what it showed of each (GM-42.3, SEC-117, SEC-119). Written whole when a run starts, read as it runs and when it resumes, and emptied when it finishes.

- A row scanned after the confirmation is never in it, so it is never sent.
- A row whose name or domains differ from what was shown, such as one a scan merged a part into, is not sent.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | primary key, foreign key to service, on delete cascade | A service still waiting goes; one answered before a pause does not go again |
| shown_name | text | no | default `''` | The name the confirmation showed; a row kept before 0010 has `''`, so it is not sent |
| shown_domains | text | no | default `'[]'`, a JSON array | The domains the confirmation showed, in its order. JSON, since the database never queries it: the run compares the whole list with the row's |

Migrations 0009 and 0010. A prune does not keep a service for this row alone: a service pruned has no row on the checklist to send.

## own_task

A task tab the user added to a service (GM-31). Shown after our four tabs, in id order. Its tab id is `own-<id>`.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | Held in the tab's id, so never given again |
| service_id | integer | no | foreign key to service, on delete cascade | |
| name | text | no | check length 1 to 300 | Unique on its service, ignoring case: unique_own_task_service_id_name on (service_id, name collate nocase) |
| updated_at | text | no | instant check | |

## own_guide

The user's own guide on one tab of a service (GM-31).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | |
| service_id | integer | no | foreign key to service, on delete cascade | |
| task | text | yes | check in the four built-in task ids | Null: an own task's guide |
| own_task_id | integer | yes | foreign key to own_task, on delete cascade | Check `check_own_guide_task`: exactly one of task and own_task_id |
| guide | text | no | json object check | Sections with any sources, or one pasted note |
| ours_fingerprint | text | no | | FNV-1a of our sections when saved, for "Our guide was updated" |
| proposal_saved_at | text | yes | instant check, `check_own_guide_proposal_saved_at` | When it was saved from a side-panel proposal (GM-41, D-GM-178). Null: written by hand. An edit keeps it; `updated_at` later means edited since. Migration 0003 |
| updated_at | text | no | instant check | |

Unique on (service_id, task) and on (own_task_id).

## Single rows

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| scan_progress | How far the scan got. `id integer primary key`, check `check_scan_progress_one_row` (id = 1). No row: not started | message_count integer, not null, check >= 0<br>• is_finished integer, not null, default 0 |
