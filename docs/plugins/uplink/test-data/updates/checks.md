# Guided account updates: checks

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

*The list.*

GM-17, GM-18, and GM-34 are low risk: checks only. DS-GM-23 `tiny` unless a row names `typical`.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-221 | Each of the five statuses can be set on S1; the stand-ins log no request and no mail sent | GM-17 | R-GM-32 | |
| C-GM-222 | In `gmail-updates-midway`, progress reads 7 to do, 2 done, 1 skipped, 1 delete, 1 unsubscribe; S12 counts like any other | GM-18 | | |
| C-GM-223 | Filtering by "to do", then by Shopping, shows only those rows.<br>• Moving S3, the only Government service, to Finance removes that group and its filter | GM-18 | | |
| C-GM-224 | Next wraps from last row to first; under a filter it skips hidden rows<br>• A collapsed Newsletters group under "to do" shows its name and 1<br>• Next into it opens it | GM-18 | | |
| C-GM-225 | While to do, S6 shows "Unsubscribe suggested"; S3 and S10 "Change email suggested"<br>• S11 shows no tag, nor do done S2 and skipped S6 | GM-34 | | |
| C-GM-226 | Moving S6 to Finance makes its tag Change email; S3 moved to Newsletters keeps it<br>• After the v2 update, S9's tag reads "Unsubscribe suggested" | GM-34 | R-GM-70 | |
| C-GM-227 | No suggestion sets a status, and the help strip says it is only a suggestion | GM-34 | | |
| C-GM-228 | In `gmail-updates-typical`, the filters, groups, and Next work over 180 rows | GM-18 | | |

*Own guides.*

GM-31 is low risk (Ken, 2026-11-13), so it gets checks only. Starts from `gmail-updates-fresh`, `gmail-updates-own-guides`, or `gmail-updates-catalog-v2`.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-229 | S1 Change email edited as sections (paragraph and steps, link buttons) shows as mine; other tabs are unchanged | GM-31 | | |
| C-GM-230 | Save, Clear, Cancel, and "Use our guide" act only on the tab on screen | GM-31 | | |
| C-GM-231 | Pasting a note replaces the sections; going back to sections replaces the note | GM-31 | | |
| C-GM-232 | A link typed as `netflix.com/help` saves with `https://`; `mailto:` and `ftp:` say "Use a web address" and Save waits | GM-31 | R-GM-56 | |
| C-GM-233 | Save drops blank sections and buttons; an all-blank Save works as Clear.<br>• On S4, sections, then Clear, show "no guide yet" again | GM-31 | | |
| C-GM-234 | Added-task names drop edge blanks; rename follows the same rules<br>• Empty, blank-only (U+3000), and case twins of a tab add nothing<br>• Removing an added task asks first; our four tabs offer no rename or remove | GM-31 | R-GM-71 | |
| C-GM-235 | "Close loyalty card" is never suggested | GM-31, GM-34 | | |
| C-GM-236 | S2's proposal sources show as the first version's sources and can be removed, not added; S11's hand-written note has none | GM-31 | | |
| C-GM-237 | A 200 KB note in every persona script saves and reloads whole | GM-31 | R-GM-71 | |
| C-GM-238 | Own-guide canaries reach no stand-in log | GM-31 | R-GM-26, R-GM-32 | |
| C-GM-239 | In `gmail-updates-catalog-v2`, S1 Change email shows mine, "Our guide was updated", View, Use our guide<br>• View shows ours read-only, and Back to yours returns<br>• The note outlasts Cancel, and goes on Use our guide or Save<br>• An own guide saved over our guide as it still is shows no note | GM-31, GM-39 | R-GM-70, R-GM-89, R-GM-90 | |

*Export and hand-over.*

GM-27 and GM-33 are high risk (privacy).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-214 | Export from `gmail-updates-own-guides` while filtered to Shopping writes all 12 services; from `gmail-updates-typical`, each of 180 once | GM-27 | | |
| C-GM-215 | Markdown and CSV both parse back, with service, category, status, and suggested task.<br>• Each task's state: shipped or not covered<br>• Both give back every `export-text` class in formats.md unchanged | GM-27 | R-GM-54, R-GM-55, R-GM-71 | |
| C-GM-216 | Own guides and "Close loyalty card" appear with their sources, marked mine<br>• The v2 export says nothing about "updated"<br>• S12 says it was added by the user | GM-27 | | |
| C-GM-217 | Send to Downlink is absent in `gmail-updates-fresh` and sits beside Export in `gmail-updates-downlink-on`.<br>• With every service unticked, Send is not offered and nothing reaches Downlink | GM-33 | R-GM-73 | |
| C-GM-218 | The hand-over shows each service with name and domains; skipped S6 is unticked until ticked | GM-33 | | |
| C-GM-219 | Downlink then lists only names and domains: no status, category, guide, or canary.<br>• S12, with no domains, is offered and listed by name | GM-33 | R-GM-24, R-GM-73 | |
| C-GM-220 | The checklist is unchanged after sending; from `gmail-updates-downlink-sent`, sending S1 and S4 adds only S4 | GM-33 | R-GM-73 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `export-path` | Names in any script | A CJK folder, spaces, an emoji folder | Written where chosen | GM-27 | |
| `export-path` | A file of that name exists | The last export's name | Replaced whole after the dialog's confirm | GM-27 | |
| `export-path` | A folder it cannot write | A read-only folder | Says it failed; no file left | GM-27 | R-GM-198 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `optout-newest-pick` | Newest link mail holds `mailto:` only, or https and `mailto:`; link mails whose clock times sort opposite to their instants, across offsets and Sydney's 2026-10-04 change hour | The newest mail by instant gives the link: its first https on the service's site, else its `mailto:`; its date in Sydney | GM-16 | R-GM-49, R-GM-67, R-GM-68 | stored in `gmail-prepare-started`, scan and open |
| `outfile-stopped` | Save dialog cancelled, or the disk-full stand-in fills mid-write; Markdown and CSV | No file, not even a partial one; disk full says it failed | GM-27 | R-GM-198 | typed at `gmail-updates-midway`, export |
| `handover-downlink-off` | Downlink turned off between opening and confirming | Nothing reaches Downlink | GM-33 | R-GM-73 | stored in `gmail-updates-downlink-on`, confirm |
