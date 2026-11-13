# Guided account updates: one service

GM-16 is high risk (outside input, privacy). D23, with fixture catalog v1 unless a row says v2 or the app. Its input classes are format ones, in [formats.md](../formats.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| List rows show name, category, and status, and no domain, address, or canary | GM-16 | R-21, R-69 |
| Four task tabs; S3 opens on Change email marked suggested; S11 opens on Change email with no tab marked | GM-16, GM-34 | |
| S1's sections show heading, text, and the guide's link buttons; a collapse holds across tabs and is gone after leaving S1 | GM-16 | |
| S7 Other emails and S1 Delete account say our sources do not cover them, with the help link where the guide has one | GM-16 | |
| S4 says "no guide yet" on every tab, takes a status, and Next still moves on | GM-16, GM-17 | |
| S1 shows its count, years, and kinds with only `netflix.com` and `mailer.netflix.com`, not the catalog's unused addresses | GM-16 | R-69 |
| S7 Unsubscribe offers the https link of 2026-09-14, the newest mail that has one, with that date | GM-16 | R-67, R-68 |
| S8 Unsubscribe offers its `mailto:`, which opens a draft in the mail-app stand-in; nothing is sent | GM-16 | R-31, R-32 |
| Every shipped tab with steps lists at least one source and its checked date | GM-16 | |
| Opening a link button and coming back leaves the scroll, filter, and open service as they were | GM-16 | |
| After the v2 update, S4 shows its new Change email | GM-16 | R-70 |
| In the app, S9 Other emails shows its one line and link, and its not-covered task says our sources do not cover it | GM-16 | R-89, R-90 |
| In the app, S10 shows the same for its Other emails and not-covered task | GM-16 | R-89, R-90 |
| In the app, S2, S3, S4, and S11 say "no guide yet" on every tab | GM-16 | R-42, R-89 |
| In the app, opening a shipped link button reaches only the link stand-in, which logs it | GM-16 | R-32, R-91 |
| Unsubscribe, its date, the seen line, and every tab follow the `list-unsubscribe`, `message` / Zones and the local-year edge, `from-domain`, and `catalog-text` classes in formats.md | GM-16 | R-48, R-56, R-197 |
| S7's unsubscribe canary shows only on its Unsubscribe tab; it is in no row, log, export, or stand-in request | GM-16 | R-21, R-32 |
| With a note written on S7 Unsubscribe, the offered link stays above it | GM-16, GM-31 | |
| In `gmail-updates-midway`, skipped S6 opens on Unsubscribe, marked suggested | GM-16, GM-34 | |
| In `gmail-updates-typical`, the extra with 120 sender addresses shows them all on its seen line, and no catalog extra | GM-16 | R-69 |
| A mail in `message` / No or bad Date is never the unsubscribe mail | GM-16 | R-49 |
| Links from every List-Unsubscribe header of one mail are combined; the first https on the service's site wins, then `mailto:` | GM-16 | R-48, R-56 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `optout-newest-pick` | Newest link mail holds `mailto:` only, or https and `mailto:`; link mails whose clock times sort opposite to their instants, across offsets and Sydney's 2026-10-04 change hour | The newest mail by instant gives the link: its first https on the service's site, else its `mailto:`; its date in Sydney | GM-16 | R-49, R-67, R-68 | stored in `gmail-prepare-started`, scan and open |
