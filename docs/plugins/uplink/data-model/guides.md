# Uplink data model: Guides

The Guides tab's runs, the guides they found and checked, the user's flags, and their ticks (GM-35 to GM-41). Every row names its service by `service_id`, on delete cascade, so removing an added service leaves nothing here (SEC-100).

A found guide names its task as the [Checklist](checklist.md) part says: `task` or `own_task_id`, exactly one. Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/services/guide_store/store.rs` and, for found guides, flags, and checked guides, `found_rows.rs`, beside the code both the Guides tab and a service's guide tabs read (NAME-016).

```mermaid
erDiagram
  guide_run ||--|{ guide_run_service : "ran for"
  guide_run ||--o{ found_guide : found
```

`service` and `own_task` are the Checklist part's; each table here has a foreign key to `service`, and found_guide to `own_task` too.

## guide_run

A find or check run, with its cap and spend (GM-37, GM-39). The highest id is the latest.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | Held by the page and the run's job |
| kind | text | no | check in ('find', 'check') | |
| started_on | text | no | day check | |
| cap_cents | integer | no | check 10 to 10,000 | The cap the user set, $0.10 to $100 (D-GM-120) |
| spent_microdollars | integer | no | default 0, check >= 0 | Spend so far, in millionths of a dollar |
| state | text | no | check in ('running', 'finished', 'at-cap', 'stopped', 'refused') | |
| refusal_text | text | yes | | Claude's own words when it refused the account. Check `check_guide_run_refusal`: only when refused |
| is_stop_asked | integer | no | default 0 | The user pressed Stop |
| is_seen | integer | no | default 0 | The user saw its summary (ERR-069) |

## guide_run_service

A service in a run: its place, its state, and its cost.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| guide_run_id | integer | no | foreign key to guide_run, on delete cascade | |
| service_id | integer | no | foreign key to service, on delete cascade | |
| position | integer | no | check >= 0 | Its place in the run |
| state | text | no | check in ('waiting', 'searching', 'done', 'left-out', 'failed') | |
| reason | text | yes | | Why it was left out or failed |
| estimate_cents | integer | no | check >= 0 | Its estimate when the run started (D-GM-073) |
| cost_microdollars | integer | no | default 0, check >= 0 | What it cost |

Primary key (guide_run_id, service_id). Index `index_guide_run_service_on_service_id`, for the cascade.

## found_guide

The guide a run found for one task of a service (GM-38).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | |
| service_id | integer | no | foreign key to service, on delete cascade | |
| task | text | yes | check in the four built-in task ids | |
| own_task_id | integer | yes | foreign key to own_task, on delete cascade | Check `check_found_guide_task`: exactly one of the two |
| guide_run_id | integer | no | foreign key to guide_run, on delete cascade | The run that found it |
| guide | text | no | json object check | Covered, with sections and sources, or not covered. Over 262,144 bytes is refused on read (GM-37.18) |
| found_on | text | no | day check | |
| checked_on | text | yes | day check | The day the user checked it. Null: not yet |

Unique on (service_id, task) and on (own_task_id). Index `index_found_guide_on_guide_run_id`.

## checked_guide

The day and sources a check gave our shipped guide for one task (GM-39). Our guides cover the built-in tasks only.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | foreign key to service, on delete cascade | |
| task | text | no | check in the four built-in task ids | |
| checked_on | text | no | day check | The day a check still matched our guide |
| sources | text | no | json array check | The sources that check read |

Primary key (service_id, task).

## guide_flag

A flag the user put on our guide or a found one for a built-in task, with an optional reason (GM-39). Never on the user's own guide, or a task the user added (GM-39.10).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | foreign key to service, on delete cascade | |
| task | text | no | check in the four built-in task ids | |
| flagged_guide | text | no | check in ('ours', 'found') | |
| reason | text | yes | check length <= 500 | The user's words, never sent (D-GM-128) |
| flagged_on | text | no | day check | |

Primary key (service_id, task).

## guide_tick, guide_check_tick

Find new's ticks and Check existing's, once the user changed one (GM-36.3, GM-39). Each its own table, kept apart. An empty table means the default ticks.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | primary key, foreign key to service, on delete cascade | |
| is_ticked | integer | no | default 0 | |

## guide_delete_ask

A service whose Find new also asks Delete account (GM-36.4). The row's presence is the fact.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| service_id | integer | no | primary key, foreign key to service, on delete cascade | |

## guide_task_pick

The tasks the next Find new run asks, for every ticked service (GM-36.12, D-GM-223). A task with no row keeps its default: Change email and Other emails on, Delete account off. Kept until changed; never sent anywhere.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| task | text | no | primary key; change-email, other-emails, or delete-account | |
| is_picked | integer | no | 0 or 1 | |
