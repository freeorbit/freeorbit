# Discover and categorize: checks

GM-13 is high risk (outside input). DS-GM-29 `tiny` with the shipped catalog unless a row says otherwise. The message format's classes are `mbox` and `message` in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-82 | A message that names no organization makes no row, by `message` / Origin missing or odd; a Sender alone makes none | GM-13 | R-GM-46 | |
| C-GM-86 | After the scan, the archive is unchanged and no stand-in logged a request | GM-13 | R-GM-32, R-GM-94 | |

*Categories and order.*

GM-14 and GM-15, low risk. From `gmail-discover-scanned`, in the app, unless a row says unit.

*Add by name.*

GM-32, low risk. From `gmail-discover-scanned` unless a row names `gmail-discover-added`.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `scan-message` | Kind words not in English | Subjects "Ihre Rechnung", "領収書", "Счёт" | No kind | GM-13 | |
| `scan-message` | Looks like another service | 2 receipts each from "Northbank" <alerts@not-northbank.test>; `nοrthbank.test` (Greek omicron) as U-label and A-label; `alpha-bakery.github.io` and `beta-tools.github.io` | One row per registrable domain; the U- and A-label forms are one row; none joins S2 or is GitHub | GM-13 | R-GM-34, R-GM-56 |
| `scan-message` | No one to make a row for | `noreply@sendgrid.net` naming no other organization; Mara to herself; Mara to her new address | No row | GM-13 | R-GM-19, R-GM-104 |
| `scan-message` | Sent to mixed recipients | One sent mail: To a contact, Cc `bookings@harbourview-lettings.test`, Bcc Zoë at `example.org` | F8 gains one; no personal row | GM-13 | |
| `scan-message` | Catalog service address (unit, fixture v1) | `notices@govmail-shared.test`, listed under S3; `other@govmail-shared.test` | The first joins S3 as Government; the second stays apart | GM-13, GM-14 | R-GM-41 |
| `scan-message` | Gmail labels only | Promotions or Social in `X-Gmail-Labels` on 3 mails from one organization, no kind | A row by repetition; no kind or category from the label | GM-13, GM-14 | R-GM-47 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `sweep-kill-resume` | Hard quit during `large`'s scan at three points: before, inside, and after the organization with 20,000 messages | Rows found before the quit are kept; after restart and resume each count equals the manifest, the big one in one row, none doubled | GM-13 | R-GM-38, R-GM-102 | stored in `gmail-discover-paused`, resume, hard quit, restart |
