# App: data model

What core keeps in `app.sqlite`, how it is shaped, and what removes it. Each part's SQL is in its store module in `crates/core/src/storage/` (D-APP-091). Chunk 38t rebuilds the schema from this, as one starting migration (D-APP-084), and the code review checks it against this and the [data standards](../workflow/data-standards.md). Each plugin's own file has its own model: [Uplink](../plugins/uplink/data-model.md) and [Downlink](../plugins/downlink/data-model.md).

## At a glance

- **Store.** SQLite, `app.sqlite` in the data folder, through rusqlite with bundled SQLite, following the data standards and their SQLite part. Every table is `STRICT`.
- **Size.** 18 tables in 5 parts. The largest is `approved_file`, at a few dozen rows; every table is small.
- **Main things kept.** The user's settings, each plugin's install and what it was allowed, where each journey was left, the files and hosts a plugin was given, and the jobs running.
- **Who else reads it.** Nobody directly. Plugins reach their rows through `PluginContext`. Uplink keeps `approved_file.id` in its own file (FREE-FILE).
- **Deleting.** A plugin's row stays after an uninstall. Delete data (APP-08) removes its work rows: files, hosts, targets, jobs, help, tool uses, and journey place.
- **Exceptions.** DATA-TIME on `job`: no `updated_at`, since a checkpoint rewrites it many times a second on a hot path and nothing reads when. DATA-KEY: text keys where the id is fixed by something outside, a plugin's manifest id, a model id, an address.

## Parts

| Part | What it keeps | Tables | Stories |
| --- | --- | --- | --- |
| Settings | The user's choices, and what the app last did | app_setting, app_state, local_model_ready, cloud_address_confirmed, claude_spend | APP-01, APP-12, APP-20, APP-22, APP-26, APP-39, APP-44 |
| Plugins | Each plugin's install, and what the user allowed it | plugin, plugin_approved_line, plugin_declined_ai_tool, keychain_entry, plugin_tool_use, plugin_tool_choice, tool_server | APP-04 to APP-08, APP-33 |
| Journeys | Where each journey was left, and help the user hid | journey_place, hidden_help | APP-09 to APP-11 |
| Files and hosts | The files, save targets, and hosts a plugin was given | approved_file, save_target, approved_host | GM-01, APP-04 |
| Jobs | Each running or stopped job, for the status bar | job | APP-10 |

## Settings

The user's choices are one typed row, so each has its type, its check, and its fresh-install default in the schema, in place of one row per key (DATA-JSON).

### Single rows

Each table holds one row, `id integer primary key check (id = 1)`, which the app inserts with `insert or ignore` when it opens the file, so every default comes from the schema.

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| app_setting | The user's choices | is_privacy_accepted integer, not null, default 0 (APP-01)<br>• is_assistant_on integer, not null, default 0 (APP-12)<br>• appearance text, not null, default 'dark', check in ('light', 'dark')<br>• accent text, not null, default 'amber' (D-DS-203), check in ('sage', 'blue', 'violet', 'amber')<br>• look_scheme text, not null, default 'breeze', check in ('breeze', 'sage')<br>• look_density text, not null, default 'comfortable', check in ('comfortable', 'compact')<br>• look_font text, not null, default 'noto', check in ('noto', 'system')<br>• look_text_size text, not null, default 'normal', check in ('normal', 'small', 'large')<br>• look_corners text, not null, default 'breeze' (the look's own), check in ('breeze', 'square', 'round')<br>• is_update_check_on integer, not null, default 0 (APP-20)<br>• ollama_address text, not null, default 'http://127.0.0.1:11434'<br>• default_model text, null: no model picked<br>• cloud_address text, null: no cloud model set<br>• cloud_model text, null: as cloud_address, check (cloud_address is null) = (cloud_model is null)<br>• is_claude_confirmed integer, not null, default 0<br>• launch_when_paused text, not null, default 'ask', check in ('ask', 'resume', 'catalog') (APP-11.6)<br>• look_name text, not null, default 'freeorbit', check in ('freeorbit', 'breeze') (APP-39)<br>• look_motion text, not null, default 'system', check in ('system', 'reduce', 'full') (APP-26.14)<br>• look_panels text, not null, default 'glass', check in ('glass', 'solid'): Solid panels (APP-26.15, D-APP-167)<br>• look_title_bar text, not null, default 'own', check in ('own', 'system'), read at launch (APP-39.14)<br>• is_support_notice_on integer, not null, default 1 (APP-47)<br>• is_support_given integer, not null, default 0 (APP-47)<br>• updated_at text, not null |
| app_state | What the app last did, which the user does not set | last_backup_at text, null: never backed up<br>• restored_backup_made_at text, null: no restore waiting to be reported<br>• last_update_check_at text, null: never checked<br>• downloading_model_id text, null: no model downloading; set beside the app's download job<br>• setup_step text, null when fresh, check in ('look', 'comfort', 'updates', 'assistant', 'done') (APP-46)<br>• 0007 sets it 'done' where the promise was accepted, as a restore does (D-APP-145)<br>• first_run_at text, null until the promise is accepted (APP-47)<br>• first_job_done_at text, null until a job first finishes<br>• support_not_now_at text, null until Not now on the support card<br>• 0009 sets first_run_at to its own time where the promise was accepted (D-APP-149) |

Each flag above is SQLITE-BOOL's `check (x in (0, 1))`, and each instant FREE-TIME's check.

### local_model_ready

A local model that was downloaded and seen to answer.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| model_id | text | no | primary key | The model list's id |
| ready_at | text | no | instant check | |

### cloud_address_confirmed

A cloud address the user confirmed sending to.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| address | text | no | primary key | As the user typed it, trimmed |
| confirmed_at | text | no | instant check | |

### claude_spend

What the app spent on Claude in one local month (APP-44, D-APP-046). Kept when the key is removed.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| month | text | no | primary key, check like '____-__' | The user's local month |
| spent_usd_micros | integer | no | default 0, check >= 0 | Counted from Claude's usage |
| estimated_usd_micros | integer | no | default 0, check >= 0 | Estimated, so Settings can mark it |

## Plugins

Each plugin the app knows, from its first install, and what the user allowed it.

```mermaid
erDiagram
  plugin ||--o{ plugin_approved_line : approved
  plugin ||--o{ plugin_declined_ai_tool : declined
  plugin ||--o{ keychain_entry : keeps
  plugin ||--o{ plugin_tool_use : allows
  plugin_tool_use ||--o| plugin_tool_choice : uses
  tool_server ||--o{ plugin_tool_choice : serves
```

### plugin

One plugin, from its first install. The row stays after an uninstall, so a reinstall finds the data the user kept.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | text | no | primary key | The manifest's id, which never changes |
| is_installed | integer | no | default 0 | |
| is_enabled | integer | no | default 0, check not (is_enabled = 1 and is_installed = 0) | Off is the Catalog's switch |
| approved_version | text | yes | | The version the user approved; null before the first approval |
| assistant_model | text | yes | | The model this plugin's assistant uses; null for the app's default |
| is_model_tip_dismissed | integer | no | default 0 | The user closed the panel's tip on picking a model |
| created_at | text | no | instant check | |
| updated_at | text | no | instant check | Set on each change |

`lines_recorded` goes: it marked installs from before approved lines were kept, and after the reset every install records them.

### plugin_approved_line

One manifest line the user approved, so an update that adds a line asks again (APP-05).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key with line; foreign key to plugin, on delete cascade | |
| line | text | no | | The line's stable key, such as `host:imap` |

### plugin_declined_ai_tool

An optional AI action the user turned down at install.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key with tool_id; foreign key to plugin, on delete cascade | |
| tool_id | text | no | | The manifest's AI action id |

### keychain_entry

The name of one keychain entry the app or a plugin stored, so uninstall and Delete data can remove it, and a restore can say which sign-ins are missing. The secret itself is only in the keychain.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | |
| plugin_id | text | yes | foreign key to plugin, on delete cascade | Null for the app's own, such as the cloud and Claude keys |
| secret_name | text | no | unique with ifnull(plugin_id, '') | |

### plugin_tool_use

What the user allows for one of the plugin's tool uses (APP-33).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key with use_id; foreign key to plugin, on delete cascade | |
| use_id | text | no | | The manifest's tool use id |
| permission | text | no | default 'ask', check in ('ask', 'allow', 'off') | A restore sets every row back to ask |

### plugin_tool_choice

The tool picked for a tool use, on one tool server. Its own table, so removing a server takes the pick with it and leaves the permission.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key with use_id; foreign key (plugin_id, use_id) to plugin_tool_use, on delete cascade | |
| use_id | text | no | | |
| tool_server_id | integer | no | foreign key to tool_server, on delete cascade | |
| tool | text | no | | The tool's name on that server |

### tool_server

A tool server the user added, in the order added.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | Order of adding |
| address | text | no | unique | |
| created_at | text | no | instant check | |

## Journeys

### journey_place

Where a plugin's journey was left (APP-09 to APP-11).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key; foreign key to plugin, on delete cascade | |
| part | text | no | default '' | Empty for the overview |
| item | text | no | default '' | The step in the part; empty until a part page sets it |
| use_order | integer | no | unique | Higher was used later; the most recent opens at launch. Not a key, so DATA-KEY's rule on max + 1 does not reach it |

### hidden_help

A help box the user hid on one step.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key with step_id; foreign key to plugin, on delete cascade | |
| step_id | text | no | | |

## Files and hosts

What the user gave a plugin through core's pickers (APP-04). Each is under a key the manifest names.

```mermaid
erDiagram
  plugin ||--o{ approved_file : given
  plugin ||--o{ save_target : given
  plugin ||--o{ approved_host : given
```

### approved_file

One file the user chose under a manifest key. A key holds an ordered list (D-APP-083).

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key autoincrement | Never given to another file, since a plugin keeps it (FREE-FILE); the API's `entry` |
| plugin_id | text | no | foreign key to plugin, on delete cascade | |
| file_key | text | no | | The manifest's key, was `key` |
| path | text | no | | Updated when the user finds a moved file |
| name | text | no | | |
| size_bytes | integer | no | check >= 0 | |
| file_id | text | yes | | The OS's id for the file at the pick: device and inode, or Windows's file index. Added in CH-99 (D-PW-022) |
| modified_at | text | yes | instant check | The file's modified time at the pick, CH-99. A delete refuses when it or `file_id` differs |
| created_at | text | no | instant check | |
| updated_at | text | no | instant check | |

### save_target

Where a plugin may write, under a manifest key.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key with target_key; foreign key to plugin, on delete cascade | |
| target_key | text | no | | Was `key` |
| path | text | no | | |
| is_folder | integer | no | | A folder, or one file |
| updated_at | text | no | instant check | |

### approved_host

A host the user approved for a manifest host line, such as their provider's IMAP server.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| plugin_id | text | no | primary key with host_id; foreign key to plugin, on delete cascade | |
| host_id | text | no | | The manifest's host line id |
| host | text | no | | |
| port | integer | no | check between 1 and 65535 | |
| updated_at | text | no | instant check | |

## Jobs

### job

One job the status bar shows, by its owner and kind; starting the same kind again reuses the row.

| Field | Type | Null | Key or constraint | Notes |
| --- | --- | --- | --- | --- |
| id | integer | no | primary key | The API's job id stays `<owner>:<kind>`, made from the two fields |
| plugin_id | text | yes | foreign key to plugin, on delete cascade | Null for the app's own jobs, such as a model download |
| kind | text | no | unique with ifnull(plugin_id, '') | |
| state | text | no | check in ('running', 'paused', 'failed', 'done') | |
| title | text | no | | |
| part | text | no | default '' | |
| done_count | integer | no | default 0, check >= 0 | |
| total_count | integer | no | default 0, check >= 0 | 0 while unknown |
| message | text | no | default '' | |
| created_at | text | no | instant check | No `updated_at`: see Exceptions |

## Indexes

Every table is small, so only keys and the hot path's lookups are indexed.

| Query | Index | Hot path |
| --- | --- | --- |
| A plugin's files under a key, in order | index_approved_file_on_plugin_id_file_key_id, on approved_file (plugin_id, file_key, id) | Takeout read's file list |
| A job by owner and kind, at each checkpoint | unique_job_owner_kind, on job (ifnull(plugin_id, ''), kind) | Job runner and checkpoints |
| A keychain entry by owner and name | unique_keychain_entry_owner_name, on keychain_entry (ifnull(plugin_id, ''), secret_name) | none |
| A plugin's keychain entries, and the cascade when it goes (PERF-050) | index_keychain_entry_on_plugin_id, on keychain_entry (plugin_id) | none |
| A plugin's jobs, and the cascade when it goes (PERF-050) | index_job_on_plugin_id, on job (plugin_id) | none |
| The last-used journey | unique_journey_place_use_order | Launch |
| Tool choices of a server, when it is removed | index_plugin_tool_choice_on_tool_server_id | none |

## Sensitive data

| Field | Why it is sensitive | How it is kept |
| --- | --- | --- |
| approved_file.path, name; save_target.path | Personal: the user's folders and file names | Plain; `secure_delete` overwrites them when deleted |
| approved_host.host | Says who the user's mail provider is | Plain |
| cloud_address, ollama_address, tool_server.address | Where the user sends text | Plain |
| keychain_entry.secret_name | Names a keychain entry, never its secret | Plain; the secret is only in the OS keychain |

## Keeping and deleting

- **How long.** Nothing expires on a timer. `claude_spend` keeps every month.
- **Deleting.**

| Action | What it deletes |
| --- | --- |
| Uninstall, keeping data (APP-07) | The plugin's keychain entries and their `keychain_entry` rows; `is_installed` and `is_enabled` go to 0 |
| Uninstall with its data, or Delete data (APP-08) | As above, and the plugin's folder, `journey_place`, `approved_file`, `save_target`, `approved_host`, `job`, `hidden_help`, and `plugin_tool_use` rows, which take `plugin_tool_choice` with them |
| Remove a tool server | Its row, and every `plugin_tool_choice` on it, by cascade |
| Restore a backup | Every `job` and `save_target`; each `plugin_tool_use` back to ask; any tool server no longer there |
| Forget a chosen file | That `approved_file` row; the plugin clears its own note on it |
| Delete a chosen file (CH-99, D-PW-022) | The file on disk, only when its id, size, and modified time match the pick; then that row |

The plugin row itself is never deleted, so its cascades only matter if a later chunk removes plugins for good.

## Migrations

- **How they run.** `crates/core/migrations/0001-schema.sql`, then `0002-launch-when-paused.sql` (39f), `0003-look-name.sql` and `0004-look-name-kept.sql` (CH-57), `0005-look-motion.sql` (CH-58), `0006-look-title-bar.sql` (CH-61), through `0011-look-panels.sql` (CH-85), run by `rusqlite_migration` when core opens the file. After it ships, DATA-MIGRATE holds in full, and its fingerprint starts the released list again (FREE-START).
- **Triggers.** Each table with `updated_at` has a trigger that sets it on a change, named `trigger_<table>_updated_at`.
- **A large table.** None.
