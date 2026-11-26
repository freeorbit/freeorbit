# Uplink test data: Discover and categorize, cases

The rules, the input classes, and the edge-case fixtures. Part of [Discover and categorize](README.md).

## Rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-103 | Evidence and citations | craft | Kind words planted only in a body, beside a body canary, never yield a kind or a row | GM-13 | 2026-11-13 |
| R-GM-240 | State | craft | A merged row's two parts are recorded apart, each record with its own marker.<br>• A status, a category, an own guide, and an added task each<br>• After a merge, split, new scan, and restart, each matches its part<br>• So a check finds any record lost, doubled, or moved | GM-43 | 2026-11-26 |

## Input classes

*Cases.*

GM-13 is high risk (outside input). DS-GM-29 `tiny` with the shipped catalog unless a row says otherwise. The message format's classes are `mbox` and `message` in [formats.md](../formats.md).

GM-14 and GM-15, low risk. From `gmail-discover-scanned`, in the app, unless a row says unit.

GM-32, low risk. From `gmail-discover-scanned` unless a row names `gmail-discover-added`.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `scan-message` | Kind words not in English | Subjects "Ihre Rechnung", "領収書", "Счёт" | No kind | GM-13 | |
| `scan-message` | No one to make a row for | `noreply@sendgrid.net` naming no other organization; Mara to herself; Mara to her new address | No row | GM-13 | R-GM-19 |
| `scan-message` | Sent to mixed recipients | One sent mail: To a contact, Cc `bookings@harbourview-lettings.test`, Bcc Zoë at `example.org` | F8 gains one; no personal row | GM-13 | |
| `scan-message` | Catalog service address (unit, fixture v1) | `notices@govmail-shared.test`, listed under S3; `other@govmail-shared.test` | The first joins S3 as Government; the second stays apart | GM-13, GM-14 | R-GM-41 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `gmail-discover-merge-keeps` | F12's `orbitfare.invalid` part recorded before the merge.<br>• More mail: the other part; or the recorded one, counts swapped<br>• Merged by: reading `tiny`; or (unit) an older store, opened now<br>• Then: Split; a new scan; a restart; (unit) a plugin update | Merged: counts add, years span both, kinds join.<br>• It shows the status, category, and guides of the part with more mail<br>• Split: each part has exactly what it had, matched by marker<br>• Still split, each its own, after a scan, restart, and update | GM-43 | R-GM-240 | stored in `gmail-discover-parts-recorded`, then read `tiny`, scan, Split, scan, restart |
| `gmail-discover-merged-set-split` | On `gmail-discover-merged`'s F12, set: the status; the category; my guide on Change email; all three. Then Split and restart | What I set is on both parts, in place of what each had.<br>• What I did not set stays each part's own (D-GM-204)<br>• No own guide or added task is doubled or moved to the other part | GM-43 | R-GM-240 | typed at `gmail-discover-merged`, then Split, restart |
