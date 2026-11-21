-- Each Takeout file the user chose, by core's entry: what it holds, and
-- whether it was read (D-GM-149, D-GM-152, D-GM-154). `kinds` lists mail,
-- contacts, and calendars, or is NULL until known. `state` is chosen, read,
-- or replace: a file with another export's mail waiting on the user's answer.
CREATE TABLE takeout_file (
    entry INTEGER PRIMARY KEY,
    kinds TEXT,
    state TEXT NOT NULL DEFAULT 'chosen'
);
-- The export the read mail came from: mail comes from one (D-GM-151).
CREATE TABLE takeout_mail_export (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    export TEXT NOT NULL
);
-- Why the files last added were refused, shown until the next add, removal,
-- or read (D-GM-151, D-GM-165).
CREATE TABLE takeout_refused (
    n INTEGER PRIMARY KEY,
    line TEXT NOT NULL
);
