# Uplink test data: Discover and categorize, data

DS-GM-29 and the journey states that start from it. Part of [Discover and categorize](README.md).

## DS-GM-29. Scan-rules mailbox

Covers: GM-13, GM-14, GM-15, GM-32, GM-43
Starts from: `gmail-prepare-started`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney |
| Mail | DS-GM-23 `tiny` (S1 to S11, with one subscription mail added to S5) plus F1 to F16 below, in one Takeout |
| Profiles | `tiny`: 27 rows; `tiny-early`: `tiny` without F12's `orbitfare.test` mail, F12 from `orbitfare.invalid` alone; `small` adds DS-GM-23 `small`'s extras; `large` for progress, pause, and quit, with one organization of 20,000 messages |
| Catalog | The shipped catalog in the app, which only S1, S5, S9, and S10 hit (R-GM-89); fixture v1 and v2 in unit runs (R-GM-41) |
| Markers | `DLPH-D29-`; a canary in every subject, address, and body (R-GM-21, R-GM-101); F12 to F16, and the records planted in `gmail-discover-parts-recorded` (R-GM-240) |
| Checked in | [scan](cases.md#input-classes), [groups](cases.md#input-classes), [add](cases.md#input-classes), [merge](cases.md#edge-case-fixtures) |

Score is on 2026-11-13 in Sydney (GM-15.6, GM-15.7).

| # | Domains | Mail | Kinds | Category | Score | Proves |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | `ledgerline.test` | 9 statements, 2010 to 2026-10 | statement | Finance | 6 | Kind rule; year at the Sydney edge |
| F2 | `parcelpost.test` via `sendgrid.net` | 7 order and shipping, 2024-03 to 2026-10 | order, shipping | Shopping | 5 | Platform is not a row |
| F3 | `tunebox.test`, `billing.tunebox.test`, `news.tunebox.test` | 12 subscription, 2023-01 to 2024-08 | subscription | Subscriptions | 3 | Subdomains are one row; active within three years |
| F4 | `riverside-gazette.test` via `blastmail.test` | 20 with List-Id and List-Unsubscribe, 2014-02 to 2020-06 | list headers | Newsletters | -5 | Unknown platform; list rule; both penalties |
| F5 | `mixed-signals.test` | 2 invoices, 2 orders, 2025-12 to 2026-02 | invoice, order | Finance | 5 | First kind that maps wins; orders add nothing on top of bills |
| F6 | `welcomely.test` | 6: sign-up, welcome, verify, password, 2026-05 to 2026-09 | those four | Unsorted | 5 | No category from these; account kind |
| F7 | `quietco.test` | 3, "invoice" only in bodies, 2019-02 to 2019-08 | repetition | Unsorted | -3 | Row by repetition; body unread (R-GM-103); five years quiet |
| F8 | `harbourview-lettings.test` | 1 sent by Mara to `support@`, 2026-03 | you wrote | Unsorted | 6 | Row from sent mail; team address |
| F9 | `kindred-savings.test` | 4 statements, welcome, password, 2017-03 to 2018-09 | statement and two | Finance | 3 | Neutral kinds do not conflict; account and bills add |
| F10 | `chorus.test` | 5 with Gmail's Social label, 2025-12 to 2026-10 | repetition | Unsorted | 2 | Social only from catalog, user, or assistant |
| F11 | `brightcart.test` | 2 receipts with list headers, 2024-06 to 2024-07 | receipt, list headers | Shopping | 3 | Receipt maps before list headers |
| F12 | `orbitfare.test` (10 order and shipping, 2018-04 to 2026-10) and `orbitfare.invalid` (4 receipts, 2024-02 to 2025-03) | 14 | order, shipping, receipt | Shopping | 5 | Two endings, one row; ties F2, more mail first |
| F13 | `tidewater.test` | 6 with List-Id named "Harbour Weekly", 2026-01 to 2026-10 | list headers | Newsletters | -1 | Name only: apart from F14 |
| F14 | `bayside-press.test` | 3 with List-Id named "Harbour Weekly", 2026-04 to 2026-09 | list headers | Newsletters | -1 | Name only: apart from F13 |
| F15 | `pillar.test` | 4 with List-Id named "Pillar Digest", 2025-12 to 2026-08 | list headers | Newsletters | -1 | Label only: apart from F16 |
| F16 | `pillar.invalid` | 2 receipts, 2026-02 and 2026-06 | receipt | Shopping | 4 | Label only: apart from F15 |

- **The points.** An account kind gives 3, then 3 for bills or else 2 for other mail kinds; F9 shows account and bills adding up, and F5 orders adding nothing on top of bills. F1 (6) still scores above F9 (3), so `gmail-discover-arranged`'s drag of F9 above F1 still changes the order.
- **Endings.** `.test` and `.invalid` are each a one-part ending, so `orbitfare.test` and `orbitfare.invalid` differ only in their ending.
- **Unit only**, with fixture catalog v1: `ebay.com` and `ebay.com.au`, both named by their label, are one row; `gumtree.com.au` stays apart. Real service domains, so a two-part ending is read as one ending.

Not rows:

- one mail from Ada Brennan at `example.com`, with no kind;
- 3 mails Mara sent to Zoë at `example.org`, a personal mailbox host, so no row;
- one "Re: dinner" mail from Moonbeam at `example.net`;
- one mail from Mara to herself.

F1's oldest mail is at 2009-12-31T14:00Z, which is 2010 in Sydney.

## Journey states

Each starts from an empty app home with DS-GM-29 `tiny`, Mara, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-discover-ready` | DS-GM-29 read and the summary continued; Accounts open, not scanned; scan explanation shown |
| `gmail-discover-paused` | DS-GM-29 `large`, scan paused at half; the rows so far shown |
| `gmail-discover-arranged` | From `gmail-discover-scanned`: F10 moved to Social, F7 to Work, F9 dragged above F1, both explanations hidden |
| `gmail-discover-added` | From `gmail-discover-scanned`: "  spotify " and "Lumen Credit Union" added by name |
| `gmail-discover-scanned` | DS-GM-29 `tiny` read and scanned with the shipped catalog: 27 rows (S1 to S11, F1 to F16, F12 one row of two endings); both explanations shown; archive unchanged (R-GM-94) |
| `gmail-discover-suggested` | From `gmail-discover-scanned`, a Suggest categories run's answers stored, then AI off; none confirmed.<br>• F6 Health, account no<br>• F7 Work, unsure<br>• F10 Social, account yes |
| `gmail-discover-parts-recorded` | DS-GM-29 `tiny-early` read and scanned; F12's `orbitfare.invalid` row recorded, each with its marker (R-GM-240).<br>• Done, moved to Finance<br>• My Change email guide, with the own-guide canary<br>• The added task "Loyalty points" |
| `gmail-discover-merged` | From `gmail-discover-parts-recorded`, then DS-GM-29 `tiny` read and scanned. F12 is one row showing the `orbitfare.test` part's to do, Shopping, and no own guide |
