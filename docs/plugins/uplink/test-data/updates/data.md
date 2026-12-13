# Guided account updates: data

### DS-GM-23. Checklist mailbox

Covers: GM-16, GM-17, GM-18, GM-27, GM-31, GM-33, GM-34. Also the base of DS-GM-24, and of the Guides tab data that 37b redraws.
Starts from: `gmail-prepare-started`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, fixed today 2026-11-13 |
| Profiles | `tiny`: the 12 services below. `small`: those and 28 generated `.test` services, 40 in all. `typical`: 180 |
| No-guide count | Each profile's count of rows marked as having no guide, in the manifest:<br>• services with no guide<br>• less Shopping and Newsletters ones with an unsubscribe link the Unsubscribe tab offers |
| Markers | `DLPH-D23-` only; canaries `DLPH-D23-CANARY-<KIND>-<n>` (R-GM-21, R-GM-29) |
| Catalog | Fixture catalog v1 and v2 for unit and tool runs (R-GM-41); the shipped catalog in the app (R-GM-89, [states](#journey-states)) |
| Checked in | [service](cases.md), [list](cases.md), [own-guide](cases.md), [export](cases.md) |

| # | Service | Mail domains | Category | v1 guide | What it proves |
| --- | --- | --- | --- | --- | --- |
| S1 | Netflix | `netflix.com`, `mailer.netflix.com` | Subscriptions | Change email, Other emails; checked 2026-05-02 | Real domain; subdomains are one row; one-click unsubscribe |
| S2 | Northbank | `northbank.test` | Finance | Both; checked 2025-09-30 | Stale ours; v2 rewrites Change email |
| S3 | Revenue Office | `revenue-office.test` | Government | Both; names Change email | Suggestion named by the guide |
| S4 | Harbour Clinic | `harbour-clinic.test` | Health | None; v2 adds Change email | Gap on every tab |
| S5 | Etsy | `etsy.com` | Shopping | Change email; names Change email; checked 2026-11-13 | Guide beats the category default |
| S6 | Corner Shop | `corner-shop.test` | Shopping | None | Category suggests Unsubscribe |
| S7 | Weekly Digest | `weekly-digest.test` | Newsletters | None | https and `mailto:` links over 5 dates |
| S8 | Club News | `club-news.test` | Newsletters | None | `mailto:` only, opens a draft |
| S9 | Facebook | `facebookmail.com` (catalog also lists `facebook.com`) | Social | Both; checked 2024-01-10; v2 names Unsubscribe | Suggestion from a newer guide |
| S10 | GitHub | `github.com` | Work | Both; names Delete account | A never-suggested name falls back to the category |
| S11 | Odd Sender | `odd-sender.test` | Unsorted | None | No suggestion, no tag |
| S12 | Spotify | None (added by name) | Unsorted | Both, matched by name | Added service with a shipped guide |

- Each guide tab has one to three sections, each with zero to two link buttons to `.invalid` hosts (R-GM-35), and at least one source with a checked date.
- S1 to S11 have 3 to 30 messages each, from 2009 to 2026, each with a body, subject, address, and unsubscribe canary.
- S7's newest mail (2026-10-20) has no link. The 2026-09-14 mail has https and `mailto:`, and older ones have other links.
- S7's 2026-09-14 link carries the unsubscribe canary in its path. In `typical`, one generated Subscriptions extra has 120 sender addresses on its own two domains, and its catalog entry lists two it never uses.
- The generated extras spread over all nine categories, and a third have a v1 guide. One Finance extra has Change email only, and one Newsletters extra has an added task (both kept for the Guides tab, parked until 37b).
- In `small`, one Shopping extra and one Newsletters extra have no guide and no unsubscribe link in any mail, so their rows keep the no-guide mark. S6, S7, and S8 have no guide but have a link the Unsubscribe tab offers, so their rows show no mark.

## Journey states

Each starts from an empty app home with DS-GM-23 `tiny`, Mara, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-updates-fresh` | Scanned with catalog v1. S12 added by name. Every service is to do. Help strip shown. No service opened |
| `gmail-updates-midway` | From fresh: S2 and S5 done, S6 skipped, S10 delete account instead, S7 unsubscribe. Newsletters group collapsed. No filter |
| `gmail-updates-own-guides` | From midway, own guides on four services.<br>• S2 Change email: own sections, two link buttons, two sources from a saved proposal<br>• S4 Unsubscribe and S11 Change email: own notes<br>• S5: added task "Close loyalty card", with sections |
| `gmail-updates-catalog-v2` | From `gmail-updates-own-guides`, updated to catalog v2.<br>• S2 Change email shows "our guide was updated"<br>• S1 Change email: own sections saved over our 2025-01-01 guide<br>• One step differs, so the app shows "Our guide was updated" (R-GM-89)<br>• S1: added task "Card alerts", with no guide yet |
| `gmail-updates-downlink-on` | Midway, with Downlink installed and on. Nothing sent yet |
| `gmail-updates-downlink-added` | From downlink-on: Lumen Credit Union added by name, with no guide. Nothing sent yet |
| `gmail-updates-downlink-sent` | From downlink-on: S1, S2, and S3 sent once |
| `gmail-updates-typical` | DS-GM-23 `typical`, 180 services, 60 handled across all statuses, two groups collapsed |

## In the app

The app reads the shipped catalog (R-GM-89), so only real-domain services show our guide there; `.test` services show "no guide yet". Checks on a `.test` guide or on v2 run on the fixture catalog. The states need these shipped guides, and the build fails without them.

| Service | Needs in the shipped catalog | For |
| --- | --- | --- |
| S1 Netflix | Change email with steps; missing today, so the build lists it as its one known gap (Ken, 2026-11-13) | GM-29, GM-31 |
| S5 Etsy | Change email with steps | GM-16, GM-29, GM-31 |
| S9 Facebook | Other emails as one line with its link, and a task not covered | GM-16 |
| S10 GitHub | Other emails, and a task not covered | GM-16 |
| S12 Spotify | Any guide, matched by name | GM-32 |
