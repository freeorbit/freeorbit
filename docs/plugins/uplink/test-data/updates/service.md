# Guided account updates: one service

GM-16 is high risk (outside input, privacy). D23, with fixture catalog v1 unless a row says v2 or the app.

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
| After the v2 update, statuses stay, and S4 shows its new Change email | GM-16, GM-17 | R-70, R-72 |
| In the app, S9 Other emails shows its one line and link, and its not-covered task says our sources do not cover it | GM-16 | R-89, R-90 |
| In the app, S10 shows the same for its Other emails and not-covered task | GM-16 | R-89, R-90 |
| In the app, S2, S3, S4, and S11 say "no guide yet" on every tab | GM-16 | R-42, R-89 |
| In the app, opening a shipped link button reaches only the link stand-in, which logs it | GM-16 | R-32, R-91 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `optout-schemes` | Newest link-bearing mail has only `javascript:`, `data:`, `ftp:`, `file:` | No link offered | GM-16 | R-68 | stored in `gmail-prepare-started`, scan and open |
| `optout-http-only` | The only link is `http://` | Not offered; https, then mailto | GM-16 | R-68 | stored in `gmail-prepare-started`, scan and open |
| `optout-mailto-newest` | Web link in an older mail; `mailto:` alone in the newest | The `mailto:` and the newest date | GM-16 | R-68 | stored in `gmail-prepare-started`, scan and open |
| `optout-folded-encoded` | List-Unsubscribe folded over 3 lines with an RFC 2047 comment | The https link offered whole | GM-16 | R-48 | stored in `gmail-prepare-started`, scan and open |
| `optout-huge-header` | A 64 KB List-Unsubscribe with 200 links | The first https offered; the tab opens without a stall | GM-16 | R-48 | stored in `gmail-prepare-started`, scan and open |
| `optout-other-host` | `https://weekly-digest.test@evil.invalid/x` | Offered, marked as off-site | GM-16 | R-56 | stored in `gmail-prepare-started`, scan and open |
| `optout-dst-dates` | Two link mails in Sydney's 2026-10-04 change hour and at the same instant in other offsets | Newest by instant; date in Sydney | GM-16 | R-49, R-67 | date at `gmail-prepare-started`, scan and open |
| `optout-canary-trail` | The unsubscribe canary in a link's path | Only on the Unsubscribe tab; in no row, log, or stand-in request | GM-16 | R-21, R-32 | stored in `gmail-updates-fresh`, open S7 |
| `seen-idn-pair` | Mail from `bücher.test` and `xn--bcher-kva.test` | One service; the domain shown once | GM-16 | R-56 | stored in `gmail-prepare-started`, scan and open |
| `seen-many-senders` | 120 sender addresses for one service | All seen addresses on the line, no catalog extras | GM-16 | R-69 | stored in `gmail-prepare-started`, scan and open |
| `tabtext-markup` | Catalog section text with HTML, `<script>`, Markdown, and U+202E | Shown as plain text; nothing runs | GM-16 | | stored in `gmail-updates-fresh`, open S3 |
