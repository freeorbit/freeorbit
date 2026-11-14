# Discover and categorize: checks

GM-13 is high risk (outside input). DS-GM-29 `tiny` with the shipped catalog unless a row says otherwise. The message format's classes are `mbox` and `message` in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-78 | `gmail-discover-ready` shows the explanation: what the scan reads, that deleted mail cannot be found, and add by name; it is not the assistant. Hidden, it comes back when asked | GM-13 | R-GM-106 | |
| C-GM-79 | `gmail-discover-scanned` has 22 rows; none for Ada, Zoë, Moonbeam, Mara herself, `sendgrid.net`, or `blastmail.test` (`scan-message` No one to make a row for) | GM-13 | R-GM-102, R-GM-104 | |
| C-GM-80 | F3's three domains are one row, as are S1's two | GM-13 | | |
| C-GM-81 | Years follow `message` / No or bad Date, Date after today, Earliest real date, and Zones and the local-year edge | GM-13 | R-GM-49, R-GM-67 | |
| C-GM-82 | A message that names no organization makes no row, by `message` / Origin missing or odd; a Sender alone makes none | GM-13 | R-GM-46 | |
| C-GM-83 | Each row's count, first and last year in Sydney, kinds, and category equal the manifest; F8 shows that Mara wrote to them; F7 has no invoice kind | GM-13 | R-GM-49, R-GM-67, R-GM-102, R-GM-103 | |
| C-GM-84 | No row shows a domain, address, subject, body, or canary | GM-13 | R-GM-21 | |
| C-GM-85 | Progress moves through `large`; `gmail-discover-paused` keeps its rows, and after resume counts equal the manifest, none doubled | GM-13 | R-GM-38 | |
| C-GM-86 | After the scan, the archive is unchanged and no stand-in logged a request | GM-13 | R-GM-32, R-GM-94 | |
| C-GM-87 | Over IMAP (DS-GM-28), the stand-in log holds header fetches only and no write | GM-13, GM-26 | R-GM-33, R-GM-100 | |
| C-GM-88 | Scanning DS-GM-27 `empty` gives 0 rows; the explanation and add by name are still offered | GM-13, GM-32 | | |

*Categories and order.*

GM-14 and GM-15, low risk. From `gmail-discover-scanned`, in the app, unless a row says unit.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-68 | Every row has exactly one of the nine categories; no `.test` row is Social, Work, Government, or Health | GM-14 | R-GM-89 | |
| C-GM-69 | S1 is Subscriptions, S5 Shopping, S9 Social, and S10 Work, each named by the shipped catalog | GM-14 | R-GM-89, R-GM-90 | |
| C-GM-70 | Unit, fixture v1: S2 is Finance, S3 Government, and S4 Health; S5 stays Shopping despite its subscription mail | GM-14 | R-GM-41 | |
| C-GM-71 | By kind: F1 and F9 are Finance, F2 Shopping, F3 Subscriptions, F4 Newsletters, and F5 to F8, F10, F11 Unsorted | GM-14 | R-GM-102 | |
| C-GM-72 | `gmail-discover-arranged`'s moves and order hold after pause, resume, and restart | GM-14, GM-15 | R-GM-106 | |
| C-GM-73 | Unit, v1 to v2: the moved service keeps the user's category; the unmoved one takes v2's | GM-14 | R-GM-105 | |
| C-GM-74 | The checklist explanation says groups and order are mine to change; it is not the assistant | GM-14, GM-15 | | |
| C-GM-75 | Groups go Finance, Government, Health, Subscriptions, Social, Work, Shopping, Newsletters, Unsorted, and the order says it is a suggestion | GM-15 | | |
| C-GM-76 | F1 (9) comes before F9 (4); Unsorted runs F6, F10, F5, F7, F11, F8 | GM-15 | R-GM-102 | |
| C-GM-77 | In `gmail-discover-added`, Lumen Credit Union is last in Unsorted | GM-15, GM-32 | | |

*Add by name.*

GM-32, low risk. From `gmail-discover-scanned` unless a row names `gmail-discover-added`.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-60 | "Lumen Credit Union", added at the bottom, is a to-do row in Unsorted that says I added it | GM-32 | | |
| C-GM-61 | A name that is empty, or only space, tab, U+00A0, or U+3000, adds nothing | GM-32 | R-GM-71 | |
| C-GM-62 | "  NETFLIX " adds nothing, opens S1, and says it is already on my list; in `gmail-discover-added`, "lumen credit union" opens Lumen | GM-32 | R-GM-71 | |
| C-GM-63 | "  spotify " shows the shipped Spotify guide | GM-32 | R-GM-90 | |
| C-GM-64 | Lumen's open service says no mail is behind it, with no domains or addresses | GM-32 | | |
| C-GM-65 | Lumen can be moved, marked, and given an own guide | GM-32 | | |
| C-GM-66 | Remove asks first, and says the status and own guide go too; scanned rows have no Remove | GM-32 | | |
| C-GM-67 | "山田 Bank", the long persona name, and `=SUM(A1)` are shown as typed | GM-32 | R-GM-55, R-GM-71 | |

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
