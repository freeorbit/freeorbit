-- A key holds an ordered list of chosen files, not one (D-APP-083, GM-01).
-- An entry number is never used again, so a plugin's notes on a file never
-- match a later one. An earlier pick becomes its key's first entry.
CREATE TABLE approved_file_entry (
    entry INTEGER PRIMARY KEY AUTOINCREMENT,
    plugin_id TEXT NOT NULL,
    key TEXT NOT NULL,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    bytes INTEGER NOT NULL
);
CREATE INDEX approved_file_entry_key ON approved_file_entry (plugin_id, key, entry);
INSERT INTO approved_file_entry (plugin_id, key, path, name, bytes)
    SELECT plugin_id, key, path, name, bytes FROM approved_file;
DROP TABLE approved_file;
