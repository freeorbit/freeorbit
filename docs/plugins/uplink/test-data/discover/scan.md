# Discover and categorize: the scan

GM-13 is high risk (outside input). D29 `tiny` with the shipped catalog unless a row says otherwise. The message format's classes are `mbox` and `message` in [formats.md](../formats.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-discover-ready` shows the explanation: what the scan reads, that deleted mail cannot be found, and add by name; it is not the assistant | GM-13 | |
| A hidden explanation stays hidden after a restart, and comes back when asked | GM-13 | R-106 |
| `gmail-discover-scanned` has 22 rows; none for Ada, Zoë, Moonbeam, Mara herself, `sendgrid.net`, or `blastmail.test` (`scan-message` No one to make a row for) | GM-13 | R-102, R-104 |
| F3's three domains are one row, as are S1's two | GM-13 | |
| Years follow `message` / No or bad Date, Date after today, Earliest real date, and Zones and the local-year edge | GM-13 | R-49, R-67 |
| A message that names no organization makes no row, by `message` / Origin missing or odd; a Sender alone makes none | GM-13 | R-46 |
| Each row's count, first and last year in Sydney, kinds, and category equal the manifest; F8 shows that Mara wrote to them | GM-13 | R-49, R-67, R-102 |
| No row shows a domain, address, subject, body, or canary | GM-13 | R-21 |
| F7 has no invoice kind | GM-13 | R-103 |
| `gmail-discover-paused` keeps its rows; after resume, counts equal the manifest and none is doubled | GM-13 | R-38 |
| Progress moves through `large` | GM-13 | |
| After the scan, the archive is unchanged and no stand-in logged a request | GM-13 | R-32, R-94 |
| Over IMAP (D28), the stand-in log holds header fetches only and no write | GM-13, GM-26 | R-33, R-100 |
| Scanning D27 `empty` gives 0 rows; the explanation and add by name are still offered | GM-13, GM-32 | |
| All of the above with AI off and no model | GM-13 | R-27 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `scan-message` | Kind words not in English | Subjects "Ihre Rechnung", "領収書", "Счёт" | No kind | GM-13 | |
| `scan-message` | Looks like another service | 2 receipts each from "Northbank" <alerts@not-northbank.test>; `nοrthbank.test` (Greek omicron) as U-label and A-label; `alpha-bakery.github.io` and `beta-tools.github.io` | One row per registrable domain; the U- and A-label forms are one row; none joins S2 or is GitHub | GM-13 | R-34, R-56 |
| `scan-message` | No one to make a row for | `noreply@sendgrid.net` naming no other organization; Mara to herself; Mara to her new address | No row | GM-13 | R-19, R-104 |
| `scan-message` | Sent to mixed recipients | One sent mail: To a contact, Cc `bookings@harbourview-lettings.test`, Bcc Zoë at `example.org` | F8 gains one; no personal row | GM-13 | |
| `scan-message` | Catalog service address (unit, fixture v1) | `notices@govmail-shared.test`, listed under S3; `other@govmail-shared.test` | The first joins S3 as Government; the second stays apart | GM-13, GM-14 | R-41 |
| `scan-message` | Gmail labels only | Promotions or Social in `X-Gmail-Labels` on 3 mails from one organization, no kind | A row by repetition; no kind or category from the label | GM-13, GM-14 | R-47 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `sweep-kill-resume` | Hard quit during `large`'s scan at three points: before, inside, and after the organization with 20,000 messages | Rows found before the quit are kept; after restart and resume each count equals the manifest, the big one in one row, none doubled | GM-13 | R-38, R-102 | stored in `gmail-discover-paused`, resume, hard quit, restart |
