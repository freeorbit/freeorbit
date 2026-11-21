# Uplink data model: Journey and provider

Whether the journey runs, the provider the user picked, and the new address they typed. Part of [Uplink's data model](../data-model.md). Its SQL is in `plugins/uplink/backend/src/provider/store.rs`, and `journey` is read and written by the plugin API.

## Single rows

Each table holds one row, `id integer primary key`, named check `check_<table>_one_row` (id = 1). No row is the state named.

| Table | What its one row says | Fields, each with its type, null, and default |
| --- | --- | --- |
| journey | Whether Uplink's journey is in progress or finished (APP-09). No row: not started. The plugin API reads it, `crates/plugin-api/src/journey.rs` | status text, not null, check in ('in-progress', 'finished') |
| provider_pick | The provider the user picked (GM-04). No row: none picked | provider_slug text, not null, check (provider_slug <> ''): an id in `providers.toml`<br>• One no longer listed reads as no pick<br>• updated_at text, not null, instant check |
| new_address | The new address the user typed, and the provider it was typed for (GM-06). No row: none typed | address text, not null, check (address <> '')<br>• provider_slug text, not null, check (provider_slug <> '')<br>• updated_at text, not null, instant check |
