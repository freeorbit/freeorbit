# Downlink test data: records

Flows: Records
Covers: DR-16, DR-17

Both are high risk (privacy, irreversible). One-input cases are input classes; three edge-case fixtures remain. Every dataset runs with AI off and no model (R-DR-29).

## Rules

The core rules apply, chiefly R-DR-08, R-DR-35, R-DR-38 to R-DR-40, R-DR-55, and R-DR-56. Records' own rules are below.

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-79 | Never sent or stored | safety | The export reaches only the path the fake save dialog returns; the canary scan finds export text nowhere else, temp files included | DR-16 | 2026-11-14 |
| R-DR-80 | Input shape | craft | Export fixtures are read back with an RFC 4180 parser and compared field by field with the manifest | DR-16 | 2026-11-14 |
| R-DR-81 | State | craft | Remove fixtures run on the medium profile and assert that every canary of what was not removed is still there | DR-17 | 2026-11-14 |
| R-DR-138 | Stand-ins | craft | The fake save dialog returns one of four, and records which:<br>• A path in the test's temp folder, or a cancel<br>• A read-only folder, or a volume that fills after 1 KB | DR-16 | 2026-11-14 |

## Datasets

### DS-DR-30. Export

Covers: DR-16
Starts from: `downlink-gb-closed-set`, `downlink-rec-long-letters`, `downlink-ch-hand-kept`, `downlink-large-mix`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile; large for size |
| Data | Every kept field across the closed set (R-DR-55); 36,000 characters of letters on one request; names and notes from `sh-names`, formula starts included |
| Stand-ins | The fake save dialog, per R-DR-138 |
| Markers | `DLCANARY-D30-1` and up, in notes and letter edits |
| Checked in | [export](#input-classes); `export-csv` classes in [formats.md](formats.md) |

A passing run reads the file back equal to the manifest, with nothing written anywhere else.

### DS-DR-31. Remove

Covers: DR-17
Starts from: `downlink-rec-remove-canaries`, `downlink-gb-closed-set`, `downlink-gb-in-flight`

| Field | Value |
| --- | --- |
| Seed | `4417`, medium profile |
| Data | Quillon Bank with two requests, a canary in each removable field |
| Markers | `DLCANARY-D31-1` to `-12`, listed by field in the manifest |
| Checked in | [remove](#input-classes) |

A passing run shows exactly what was named going, and everything else unchanged.

## Input classes

*Cases.* DR-16 is high risk (privacy). Data: DS-DR-30. DR-17 is high risk (irreversible). Data: DS-DR-31.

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
| `d31-what-stays` | Remove Netflix's closed erasure with its check due, or the request where `TEST-REF-QB-01` was noted | The check leaves the overview.<br>• `TEST-REF-QB-01` stays on Quillon Bank and is in its next letter | DR-10, DR-17 | R-DR-35 | stored in `downlink-gb-closed-set` or `downlink-gb-in-flight`, remove |

## Journey states

On today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-rec-long-letters` | From `downlink-gb-in-flight`: Bright Kettle's letter as sent is 20,000 characters, and two reminders of 8,000 each were sent, 36,000 in all |
| `downlink-rec-remove-canaries` | From `downlink-medium-mix`: Quillon Bank holds an access answered in part and an erasure sent.<br>• a canary sits in its details and its reference<br>• and in each letter as sent, each note, and each date note |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
