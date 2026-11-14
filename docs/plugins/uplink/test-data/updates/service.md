# Guided account updates: one service

GM-16 is high risk (outside input, privacy). DS-GM-23, with fixture catalog v1 unless a row says v2 or the app. Its input classes are format ones, in [formats.md](../formats.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-240 | List rows show name, category, and status, and no domain, address, or canary | GM-16 | R-GM-21, R-GM-69 | |
| C-GM-241 | Four task tabs; S3 opens on Change email, marked suggested<br>• S11 opens on Change email with no tab marked<br>• In `gmail-updates-midway`, skipped S6 opens on Unsubscribe, marked suggested | GM-16, GM-34 | | |
| C-GM-242 | S1's sections show heading, text, and the guide's link buttons; a collapse holds across tabs and is gone after leaving S1 | GM-16 | | |
| C-GM-243 | S7 Other emails and S1 Delete account say our sources do not cover them<br>• With the guide's help link where it has one<br>• In the app, so do S9's and S10's not-covered tasks<br>• Their Other emails show one line and link | GM-16 | R-GM-89, R-GM-90 | |
| C-GM-244 | S4 says "no guide yet" on every tab, takes a status, and Next still moves on; in the app, so do S2, S3, and S11 | GM-16, GM-17 | R-GM-42, R-GM-89 | |
| C-GM-245 | S1 shows its count, years, and kinds with only `netflix.com` and `mailer.netflix.com`, not the catalog's unused addresses | GM-16 | R-GM-69 | |
| C-GM-246 | S7 Unsubscribe offers the https link of 2026-09-14, from the newest mail with one, dated<br>• S8 offers its `mailto:`, opening a draft in the mail-app stand-in; nothing sent | GM-16 | R-GM-31, R-GM-32, R-GM-67, R-GM-68 | |
| C-GM-247 | Every shipped tab with steps lists at least one source and its checked date | GM-16 | | |
| C-GM-248 | Opening a link button and coming back keeps the scroll, filter, and open service<br>• In the app, a shipped link button reaches only the link stand-in, logged | GM-16 | R-GM-32, R-GM-91 | |
| C-GM-249 | After the v2 update, S4 shows its new Change email | GM-16 | R-GM-70 | |
| C-GM-250 | Unsubscribe, its date, the seen line, and every tab follow their classes in formats.md.<br>• `list-unsubscribe`, `from-domain`, and `catalog-text`<br>• `message` / Zones and the local-year edge<br>• A mail under `message` / No or bad Date is never the unsubscribe mail<br>• One mail's List-Unsubscribe links combine: the first https on the site wins, then `mailto:` | GM-16 | R-GM-48, R-GM-49, R-GM-56, R-GM-197 | |
| C-GM-251 | S7's unsubscribe canary shows only on its Unsubscribe tab; it is in no row, log, export, or stand-in request | GM-16 | R-GM-21, R-GM-32 | |
| C-GM-252 | With a note written on S7 Unsubscribe, the offered link stays above it | GM-16, GM-31 | | |
| C-GM-253 | In `gmail-updates-typical`, the extra with 120 sender addresses shows them all on its seen line, and no catalog extra | GM-16 | R-GM-69 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `optout-newest-pick` | Newest link mail holds `mailto:` only, or https and `mailto:`; link mails whose clock times sort opposite to their instants, across offsets and Sydney's 2026-10-04 change hour | The newest mail by instant gives the link: its first https on the service's site, else its `mailto:`; its date in Sydney | GM-16 | R-GM-49, R-GM-67, R-GM-68 | stored in `gmail-prepare-started`, scan and open |
