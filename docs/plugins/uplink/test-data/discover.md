# Uplink test data: Discover and categorize

Flows: Discover and categorize
Covers: GM-13, GM-14, GM-15, GM-32

The header scan, categories, the suggested order, and adding a service by name, all with AI off and no model. The mail is DS-GM-23 `tiny` plus DS-GM-29's planted rows.

## Rules

The shared rules are in [core.md](core.md) and [formats.md](formats.md).

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-102 | Evidence and citations | craft | DS-GM-29's manifest gives each row's count, years, kinds, and category, with the markers of the messages behind each kind | GM-13, GM-14, GM-15 | 2026-11-13 |
| R-GM-103 | Evidence and citations | craft | Kind words planted only in a body, beside a body canary, never yield a kind or a row | GM-13 | 2026-11-13 |
| R-GM-105 | Shipping | craft | Fixture catalog v2 also changes the category of one DS-GM-29 service the user moved and one they did not | GM-14 | 2026-11-13 |
| R-GM-106 | State | craft | Category moves, the user's order, added services, and hidden explanations are checked again after a restart in the same app home | GM-13, GM-14, GM-15, GM-32 | 2026-11-13 |

## Datasets

### DS-GM-29. Scan-rules mailbox

Covers: GM-13, GM-14, GM-15, GM-32
Starts from: `gmail-prepare-started`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-GM-67) |
| Mail | DS-GM-23 `tiny` (S1 to S11, with one subscription mail added to S5) plus F1 to F11 below, in one Takeout |
| Profiles | `tiny`: 22 rows; `small` adds DS-GM-23 `small`'s extras; `large` for progress, pause, and quit, with one organization of 20,000 messages |
| Catalog | The shipped catalog in the app, which only S1, S5, S9, and S10 hit (R-GM-89, R-GM-90); fixture v1 and v2 in unit runs (R-GM-41, R-GM-105) |
| Markers | `DLPH-D29-`; a canary in every subject, address, and body (R-GM-21, R-GM-101) |
| Checked in | [scan](#input-classes), [groups](#input-classes), [add](#input-classes) |

| # | Domains | Mail | Kinds | Category | Proves |
| --- | --- | --- | --- | --- | --- |
| F1 | `ledgerline.test` | 9 statements, 2010 to 2026 | statement | Finance | Kind rule; year at the Sydney edge |
| F2 | `parcelpost.test` via `sendgrid.net` | 7 order and shipping | order, shipping | Shopping | Platform is not a row (R-GM-104) |
| F3 | `tunebox.test`, `billing.tunebox.test`, `news.tunebox.test` | 12 subscription | subscription | Subscriptions | Subdomains are one row |
| F4 | `riverside-gazette.test` via `blastmail.test` | 20 with List-Id and List-Unsubscribe | list headers | Newsletters | Unknown platform; list rule |
| F5 | `mixed-signals.test` | 2 invoices, 2 orders | invoice, order | Unsorted | Kinds that disagree |
| F6 | `welcomely.test` | 6: sign-up, welcome, verify, password | those four | Unsorted | No category from these |
| F7 | `quietco.test` | 3, "invoice" only in bodies | repetition | Unsorted | Row by repetition; body unread (R-GM-103) |
| F8 | `harbourview-lettings.test` | 1 sent by Mara | you wrote | Unsorted | Row from sent mail |
| F9 | `kindred-savings.test` | 4 statements, welcome, password | statement and two | Finance | Neutral kinds do not conflict |
| F10 | `chorus.test` | 5 with Gmail's Social label | repetition | Unsorted | Social only from catalog or user |
| F11 | `brightcart.test` | 2 receipts with list headers | receipt, list headers | Unsorted | Shopping against Newsletters |

Not rows:

- one mail from Ada Brennan at `example.com`, with no kind;
- 3 mails Mara sent to Zoë at `example.org`, a personal mailbox host, so no row;
- one "Re: dinner" mail from Moonbeam at `example.net`;
- one mail from Mara to herself.

F1's oldest mail is at 2009-12-31T14:00Z, which is 2010 in Sydney.

## Input classes

*Cases.*

GM-13 is high risk (outside input). DS-GM-29 `tiny` with the shipped catalog unless a row says otherwise. The message format's classes are `mbox` and `message` in [formats.md](formats.md).

GM-14 and GM-15, low risk. From `gmail-discover-scanned`, in the app, unless a row says unit.

GM-32, low risk. From `gmail-discover-scanned` unless a row names `gmail-discover-added`.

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

## Journey states

Each starts from an empty app home with DS-GM-29 `tiny`, Mara, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-discover-ready` | DS-GM-29 read and the summary continued; Accounts open, not scanned; scan explanation shown |
| `gmail-discover-paused` | DS-GM-29 `large`, scan paused at half; the rows so far shown |
| `gmail-discover-arranged` | From `gmail-discover-scanned`: F10 moved to Social, F7 to Work, F9 dragged above F1, both explanations hidden |
| `gmail-discover-added` | From `gmail-discover-scanned`: "  spotify " and "Lumen Credit Union" added by name |
| `gmail-discover-scanned` | DS-GM-29 `tiny` read and scanned with the shipped catalog: 22 rows (S1 to S11, F1 to F11); both explanations shown; archive unchanged (R-GM-94) |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
