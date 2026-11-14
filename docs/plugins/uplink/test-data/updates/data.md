# Guided account updates: data

### DS-GM-23. Checklist mailbox

Covers: GM-16, GM-17, GM-18, GM-27, GM-31, GM-33, GM-34. Also the base of DS-GM-24, and of the Guides tab data that 37b redraws.
Starts from: `gmail-prepare-started`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, fixed today 2026-11-13 (R-GM-67) |
| Profiles | `tiny`: the 12 services below. `small`: those and 28 generated `.test` services, 40 in all. `typical`: 180 |
| Markers | `DLPH-D23-` only; canaries `DLPH-D23-CANARY-<KIND>-<n>` (R-GM-21, R-GM-29) |
| Catalog | Fixture catalog v1 and v2 for unit and tool runs (R-GM-41, R-GM-70); the shipped catalog in the app (R-GM-89, R-GM-90, [states.md](states.md)) |
| Checked in | [service.md](service.md), [list.md](list.md), [own-guide.md](own-guide.md), [export.md](export.md) |

| # | Service | Mail domains | Category | v1 guide | What it proves |
| --- | --- | --- | --- | --- | --- |
| S1 | Netflix | `netflix.com`, `mailer.netflix.com` | Subscriptions | Change email, Other emails; checked 2026-05-02 | Real domain; subdomains are one row; one-click unsubscribe |
| S2 | Northbank | `northbank.test` | Finance | Both; checked 2025-09-30 | Stale ours; v2 rewrites Change email |
| S3 | Revenue Office | `revenue-office.test` | Government | Both; names Change email | Suggestion named by the guide |
| S4 | Harbour Clinic | `harbour-clinic.test` | Health | None; v2 adds Change email | Gap on every tab |
| S5 | Etsy | `etsy.com` | Shopping | Change email; names Change email; checked 2026-11-13 | Guide beats the category default |
| S6 | Corner Shop | `corner-shop.test` | Shopping | None | Category suggests Unsubscribe |
| S7 | Weekly Digest | `weekly-digest.test` | Newsletters | None | https and `mailto:` links over 5 dates (R-GM-68) |
| S8 | Club News | `club-news.test` | Newsletters | None | `mailto:` only, opens a draft |
| S9 | Facebook | `facebookmail.com` (catalog also lists `facebook.com`) | Social | Both; checked 2024-01-10; v2 names Unsubscribe | Suggestion from a newer guide |
| S10 | GitHub | `github.com` | Work | Both; names Delete account | A never-suggested name falls back to the category |
| S11 | Odd Sender | `odd-sender.test` | Unsorted | None | No suggestion, no tag |
| S12 | Spotify | None (added by name) | Unsorted | Both, matched by name | Added service with a shipped guide |

- Each guide tab has one to three sections, each with zero to two link buttons to `.invalid` hosts (R-GM-35), and at least one source with a checked date.
- S1 to S11 have 3 to 30 messages each, from 2009 to 2026, each with a body, subject, address, and unsubscribe canary.
- S7's newest mail (2026-10-20) has no link. The 2026-09-14 mail has https and `mailto:`, and older ones have other links.
- S7's 2026-09-14 link carries the unsubscribe canary in its path. In `typical`, one generated Subscriptions extra has 120 sender addresses on its own two domains, and its catalog entry lists two it never uses (R-GM-69).
- The generated extras spread over all nine categories, and a third have a v1 guide. One Finance extra has Change email only, and one Newsletters extra has an added task (both kept for the Guides tab, parked until 37b).
