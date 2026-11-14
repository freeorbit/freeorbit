# Downlink test data: checks

DR-16 is high risk (privacy). Data: DS-DR-30.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-151 | Exporting all of `downlink-gb-closed-set` gives one row per request | DR-16 | R-DR-55, R-DR-80 | |
| C-DR-152 | Exporting one request gives one row | DR-16 | R-DR-80 | |
| C-DR-153 | Each row holds the company, what was asked, the letters as sent in one cell, the history in date order in another, and my notes | DR-16 | R-DR-56 | |
| C-DR-154 | Every kept field is there: references, the check date, the extension and late notes, and `downlink-ch-hand-kept`'s empty due date | DR-02, DR-16 | R-DR-55 | |
| C-DR-155 | The file is CSV per RFC 4180 in UTF-8 and reads back equal to the manifest, so with every `export-csv` class | DR-16 | R-DR-11, R-DR-38, R-DR-39, R-DR-40 | |
| C-DR-156 | It is saved only through the fake dialog; nothing is sent; no export text outside the chosen path | DR-16 | R-DR-06, R-DR-18, R-DR-79 | |

*Records, remove.*

DR-17 is high risk (irreversible). Data: DS-DR-31.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-157 | Removing one of Quillon Bank's requests asks first, and names what goes with it | DR-17 | | |
| C-DR-158 | After that, its letters, dates, and notes canaries are gone; the company-details and reference canaries stay; the skip list is unchanged | DR-17 | R-DR-08, R-DR-35, R-DR-91 | |
| C-DR-159 | Removing Quillon Bank asks first and names its requests; after that none of its canaries is found, and only its skip-list entry stays, by `removed-company` | DR-17 | R-DR-08, R-DR-35, R-DR-91 | |
| C-DR-160 | A removed company from the list can be picked again, as Not sent, with none of its old canaries | DR-05, DR-17 | R-DR-35 | |
| C-DR-161 | Every other company's canaries are still there | DR-17 | R-DR-81 | |
| C-DR-162 | After each fixture below, no removed canary is in storage, logs, temp, or a new export | DR-17 | R-DR-08 | |
| C-DR-163 | What was removed leaves the counts, the late list, and the export | DR-01, DR-16, DR-17 | | |
| C-DR-164 | The app's delete-all clears the skip list; a later hand-over adds Quillon Bank's service again | DR-05, DR-17 | R-DR-91 | |
| C-DR-165 | The help says a letter already sent is not unsent | DR-17 | | walk |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `records-export-path` | Unusual names | A folder with spaces; `Rhea 山田` in NFC and NFD; a 200-byte file name | Saved there | DR-16 | R-DR-79 |
| `records-export-path` | None chosen | The dialog cancelled | No file; nothing left in temp; the step as it was | DR-16 | R-DR-79, R-DR-138 |
| `records-export-path` | A folder it cannot write | A read-only folder | A plain message; no file; nothing left in temp | DR-16 | R-DR-79, R-DR-138 |
| `remove-target` | A company's only request | A company with one request, sent | The company stays with its details; Ask counts it as a company with no request | DR-01, DR-17 | R-DR-35 |
| `remove-target` | A company with no request | The same company afterwards | The question names no request; the company goes, with its skip-list entry | DR-17 | R-DR-91 |
| `removed-company` | From the list | Quillon Bank, one list domain | That registered domain only | DR-05, DR-17 | R-DR-91 |
| `removed-company` | Typed by hand, two domains | Email on `mosspike.test`, form on `forms.moss-pike-help.test` | `mosspike.test` and `moss-pike-help.test` | DR-04, DR-17 | R-DR-91 |
| `removed-company` | One registered domain twice | Email `privacy@mail.mosspike.test`, form `https://mosspike.test/rights` | `mosspike.test` once | DR-04, DR-17 | R-DR-91 |
| `removed-company` | No domain | Only a postal address; named `Čermák & Syn` with a leading U+00A0, `ČERMÁK & SYN`, or `C` + U+030C `ermák & Syn` | One folded-name entry, the same for each | DR-05, DR-17 | R-DR-91, R-DR-137 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d30-cut-off` | Export all; the fake volume fills after 1 KB | The failure is said; no export text outside the chosen path; the part-written file is removed | DR-16 | R-DR-79, R-DR-138 | stored in `downlink-large-mix`, export |
| `d31-interrupt` | When: cancel at the question, or the app stopped before the end, then a restart. What: one of Quillon Bank's requests, or Quillon Bank | Cancel: nothing removed, every canary there. Stopped: all of what was named is gone, with the company's skip-list entry, or nothing is; never half | DR-17 | R-DR-35, R-DR-81, R-DR-91 | stored in `downlink-rec-remove-canaries`, remove |
| `d31-what-stays` | Remove Netflix's closed erasure with its check due, or the request where `TEST-REF-QB-01` was noted | The check leaves the overview.<br>• `TEST-REF-QB-01` stays on Quillon Bank and is in its next letter | DR-10, DR-15, DR-17 | R-DR-35 | stored in `downlink-gb-closed-set` or `downlink-gb-in-flight`, remove |
