# Uplink test data: Guides tab, data

Part of [the Guides tab's test data](README.md).

### DS-GM-40. Guides runs over the shared archive

Covers: GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41
Starts from: `gmail-gtab-first-open`, `gmail-gtab-no-claude`, `gmail-gtab-confirm`, `gmail-gtab-running`, `gmail-gtab-stopped`, `gmail-gtab-refused`, `gmail-gtab-cap-reached`, `gmail-gtab-review`, `gmail-gtab-check-open`, `gmail-gtab-check-confirm`, `gmail-gtab-ship-list`

| Part | Value |
| --- | --- |
| Seed and archive | DS-GM-23's archive, seed, and `small` profile, with GT21's three sent mails after its mail, in these states only (D-GM-234); no new persona |
| Fixed today | 2026-11-13 in Australia/Sydney, as formats.md gives.<br>• The `gmail-gtab-check-` states open on 2027-11-13, a year after our shipped guides were checked<br>• So GT12 to GT17's dates there fall a year later than written |
| Stand-ins | The Claude stub (R-GM-83) on loopback (R-GM-31), logging each request (R-GM-32), with the fake key (R-GM-30) |
| Markers | Stub pages and the guides it writes carry DS-GM-40's own `DLPH-` range, after DS-GM-39's (R-GM-29) |
| Canaries | DS-GM-23's mail canaries, plus the Claude-key, own-guide, edited-found-guide, and flag-reason canaries (R-GM-21) |
| Where canaries may show | Key: nowhere after save.<br>• Own guide and edited found guide: on screen and in an export<br>• Neither in a stub request<br>• Mail: never on the tab, the confirmation, or a request<br>• Flag reason: on screen on its guide only<br>• Never in a stub request or an export (D-GM-128) |
| Counts | `small` only: 33 services in the roles below, GT23 being two more of DS-GM-23's `small` services in no other role. `typical` and `large` are not run here |
| Expected counts | For `gmail-gtab-first-open`, in the manifest:<br>• the key services Find new lists: to find, and the line's gap<br>• all key services: the line's total<br>• the Other services, which neither counts |
| Catalog copy | GM-41 only. A scratch copy of the fixture catalog folder (R-GM-41) holding the current files of the GT1 I moved, GT10, and GT18, plus one README. Never the shipped catalog |
| Checked in | The stub's request log, the stored guides after a restart, the export, the Check existing list, and the catalog copy's files |

The generator gives DS-GM-23's services these roles. Each one has mail that carries mail canaries, so the confirmation and every request can be checked against them.

| Role | Count | Set up for |
| --- | --- | --- |
| GT1 Finance, Government, Health; no guide; help on the own domain | 3 | Found and kept |
| GT2 Help on a subdomain of its domain | 1 | Found and kept |
| GT3 Help only on another site | 1 | Left out, with the reason |
| GT4 Help page refused | 1 | Left out: help page refused the request |
| GT5 Added by name, no domains | 1 | Left out, with the reason |
| GT6 Catalog lists a domain the mail never used; the stub's page is there | 1 | That domain not allowed |
| GT7 My own guide on Change email; Other emails missing | 1 | Listed and sent for Other emails only |
| GT8 Newsletters; one more with a task I added | 2 | Neither counted in to find:<br>• first: not listed; its row shows no no-guide mark (GM-16)<br>• second: listed for the added task only, under Other services, unticked |
| GT9 Marked done | 1 | Unticked, says why |
| GT10 Our shipped guide; a found guide newer than ours | 1 | The switch opens on Found |
| GT11 Reply with a non-https link; reply citing a page not read | 2 | Guide not kept, its service says why |
| GT12 Ours checked 2025-10-02; the stub answers still matches | 1 | Listed "Ours, checked Oct 2025"; sections unchanged, date and sources new, no "updated" note |
| GT13 Ours checked 2025-11-12, flagged with no reason; another checked 2025-11-13 | 2 | First listed as flagged; after I remove the flag it stays listed, as stale; second not stale yet |
| GT14 A found guide I checked on 2025-09-20, current ours behind it; the stub answers steps changed | 1 | New found guide, not checked, replaces it; ours stays behind the switch |
| GT15 Ours flagged with the flag-reason canary | 1 | Listed as flagged; the reason in no request; the answer clears the flag; after I remove the flag it is listed only if stale |
| GT16 My own guide on Change email over ours checked 2025-06-01 | 1 | Mine and ours behind it not listed (G-GM-09, D-GM-129); the own-guide canary in no request |
| GT17 A found guide not checked yet, flagged | 1 | Stays in Review; not in Check existing |
| GT18 Ours, and a found guide marked checked: one matches ours except for spaces at line edges; one differs from ours only in one letter's case | 2 | First: left out of the Shipping list and counted, and one tick brings it back as date only. Second: listed as changed |
| GT19 My own guide on Change email, saved on 2026-11-11 from a side-panel proposal with two sources, each with its own marker; edited on 2026-11-12 | 1 | Listed as from the side panel. The preview says it was edited since it was found. Checked date 2026-11-11 |
| GT20 My own guide written by hand; another saved from the panel with every source removed | 2 | Neither listed. Neither shows Add to shipped catalog |
| GT21 Only mail I wrote.<br>• One to a person at its domain<br>• One to its `support@`<br>• One to a person, with the assistant's stored yes to an account | 3 | First: listed in its place, not ticked on first open, and the rows below it still ticked. Second and third: ticked by their score. No address in a request (R-GM-22) |
| GT22 A Subscriptions service whose help pages on its domain cover Other emails and say nothing on changing email | 1 | Done, counted as found, not failed.<br>• Other emails from its sources<br>• Change email kept as not in its sources; it leaves Find new (G-GM-41)<br>• Its Review row warns Change email was not covered<br>• A check of it keeps its guide (G-GM-37) |
| GT23 Shopping and Unsorted, no guide; the Shopping one's mail has an unsubscribe link | 2 | Folded under Other services, unticked on first open while the GT1s are ticked to the cap; counted in neither to find nor the progress line |

A passing run's stub log holds, for each service, only its name, its own domains, and its task names. Each found guide is still there after a restart, matched by its marker (R-GM-235).

### DS-GM-41. Catalog authoring over the target list

Covers: GM-35, GM-36, GM-37, GM-40, GM-41
Starts from: `gmail-catalog-authoring`

This is not a test of the tab. It is the developer's starting point for shipping guides to the catalog (D-GM-229), in a developer build.

| Part | Value |
| --- | --- |
| Seed and archive | Seed 20261202. One Takeout holding 3 account mails from each target in `plugins/uplink/testdata/generator/catalog-targets.toml`, sent from that target's `domain` to DS-GM-23's persona |
| Services | Public service names and domains only, never `.test`. Each target is placed in its listed category. A target with `flag` has our guide flagged with that reason |
| Fixed today | None: the app's own day, so a shipped guide's checked date is the day it was checked |
| Stand-ins | None. Claude is not connected and no key is seeded, so the developer's key goes to the keychain. Each run is real and paid, and is confirmed at Fetch |
| Markers and canaries | DS-GM-23's mail markers. No canary, since nothing here is a check |
| Checked in | The crate's tests: the file parses, each domain is listed once, and each target waits in Find new in its category or has a shipped guide |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-gtab-first-open` | DS-GM-40 imported and scanned on 2026-11-13; AI on; Claude connected to the stub.<br>• Nothing fetched; ticks and run tasks untouched; cap never set<br>• GT21's third holds a Suggest categories yes, once GT21 is built (Q-150) |
| `gmail-gtab-no-claude` | As `gmail-gtab-first-open`, with Claude not connected |
| `gmail-gtab-confirm` | `gmail-gtab-first-open`, default ticks, Fetch pressed; the confirmation is open with the $5.00 cap |
| `gmail-gtab-running` | `gmail-gtab-confirm`, then Fetch; two services done with guides stored, a third in progress at the stub |
| `gmail-gtab-stopped` | `gmail-gtab-running`, then the app closed and started again |
| `gmail-gtab-refused` | `gmail-gtab-running`, then the stub refused the account with the key canary in its text; the run ended |
| `gmail-gtab-cap-reached` | A run ended because the next service's estimate would pass the cap; the rest stay ticked |
| `gmail-gtab-review` | Two runs against the stub, on 2026-11-10 and 2026-11-13:<br>• their found guides not checked, one marked checked<br>• GT10 has Ours and Found<br>• one GT1 also has my own guide on its found guide's tab, written later<br>• one run holds GT22's found guides, its Change email not in its sources |
| `gmail-gtab-check-open` | DS-GM-40 imported and scanned on 2026-11-13, AI on, Claude connected to the stub:<br>• GT12 to GT17's guides and checked dates in place<br>• GT15 and GT17 flagged with the flag-reason canary<br>• Check existing open, ticks untouched |
| `gmail-gtab-check-confirm` | `gmail-gtab-check-open`, default ticks, Fetch pressed; the confirmation is open with the cap last used, $5.00 if none |
| `gmail-gtab-ship-list` | A developer build, from `gmail-gtab-review`, then on 2026-11-12:<br>• GT10's found guide and two GT1s with no own guide marked checked<br>• One GT1 is a service the fixture catalog lacks<br>• It also has found Delete account and added-task guides<br>• I moved the other GT1 to another category<br>• GT18's found guides marked checked; GT19 and GT20 as their roles say<br>• The catalog copy picked; today fixed at 2026-11-13 in Sydney<br>• The Shipping list open, ticks untouched |
| `gmail-catalog-authoring` | DS-GM-41 imported and scanned on the app's day; AI on; Claude not connected; every target in its category; Netflix's guide flagged; on the checklist |
