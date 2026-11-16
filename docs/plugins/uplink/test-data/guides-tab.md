# Uplink test data: Guides tab

Flows: Find guides in bulk
Covers: GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41

Redrawn lean for 37b on 2026-11-16 (D-WF-101): beyond the stories' own lines, only leak and loss guards. GM-39 and GM-41 keep their rules here; their data is drawn when their chunk starts.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-83 | Trust | craft | The Claude stub serves pages on the service's domain, a subdomain, another site, and a refused page, and logs the domains each request allows | GM-29, GM-37 | 2026-11-13 |
| R-GM-235 | State | craft | Each found guide the Claude stub writes carries its dataset marker.<br>• After a restart the stored guides are matched to the stub's log by it<br>• So a check finds any found guide lost, doubled, or changed | GM-37, GM-38, GM-40 | 2026-11-16 |
| R-GM-86 | Shipping | craft | GM-41 runs only in a developer build against DS-GM-26's scratch copy; the everyday build is checked for the absence of its control | GM-41 | 2026-11-13 |

## Datasets

### DS-GM-40. Guides runs over the shared archive

Covers: GM-35, GM-36, GM-37, GM-38, GM-40
Starts from: `gmail-gtab-first-open`, `gmail-gtab-no-claude`, `gmail-gtab-confirm`, `gmail-gtab-running`, `gmail-gtab-stopped`, `gmail-gtab-refused`, `gmail-gtab-cap-reached`, `gmail-gtab-review`

| Part | Value |
| --- | --- |
| Seed and archive | DS-GM-23's archive, seed, and `small` profile; no new mailbox or persona |
| Fixed today | 2026-11-13 in Australia/Sydney, as formats.md gives |
| Stand-ins | The Claude stub (R-GM-83) on loopback (R-GM-31), logging each request (R-GM-32), with the fake key (R-GM-30) |
| Markers | Stub pages and the guides it writes carry DS-GM-40's own `DLPH-` range, after DS-GM-39's (R-GM-29) |
| Canaries | DS-GM-23's mail canaries, plus the Claude-key, own-guide, and edited-found-guide canaries (R-GM-21) |
| Where canaries may show | Key: nowhere after save.<br>• Own guide and edited found guide: on screen and in an export<br>• Neither in a stub request<br>• Mail: never on the tab, the confirmation, or a request |
| Counts | `small` only: 15 services in the roles below. `typical` and `large` are not run here |
| Checked in | The stub's request log, the stored guides after a restart, and the export |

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
| GT8 Newsletters; one more with a task I added | 2 | Not listed; listed for the added task only |
| GT9 Marked done | 1 | Unticked, says why |
| GT10 Our shipped guide; a found guide newer than ours | 1 | The switch opens on Found |
| GT11 Reply with a non-https link; reply citing a page not read | 2 | Guide not kept, its service says why |

A passing run's stub log holds, for each service, only its name, its own domains, and its task names. Each found guide is still there after a restart, matched by its marker (R-GM-235).

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-gtab-first-open` | DS-GM-40 imported and scanned on 2026-11-13; AI on; Claude connected to the stub; nothing fetched; ticks untouched; cap never set |
| `gmail-gtab-no-claude` | As `gmail-gtab-first-open`, with Claude not connected |
| `gmail-gtab-confirm` | `gmail-gtab-first-open`, default ticks, Fetch pressed; the confirmation is open with the $5.00 cap |
| `gmail-gtab-running` | `gmail-gtab-confirm`, then Fetch; two services done with guides stored, a third in progress at the stub |
| `gmail-gtab-stopped` | `gmail-gtab-running`, then the app closed and started again |
| `gmail-gtab-refused` | `gmail-gtab-running`, then the stub refused the account with the key canary in its text; the run ended |
| `gmail-gtab-cap-reached` | A run ended because the next service's estimate would pass the cap; the rest stay ticked |
| `gmail-gtab-review` | Two runs against the stub, on 2026-11-10 and 2026-11-13:<br>• their found guides not checked, one marked checked<br>• GT10 has Ours and Found<br>• one GT1 also has my own guide on its found guide's tab, written later |

## Input classes

Relies on the `guide-link` classes in [formats.md](formats.md#input-classes), and the App's `claude-reply` classes. Here a failing link means the whole guide is not kept, and a refusal echoing the key stops the run and keeps the guides already found (R-GM-25, R-GM-59).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `gmail-gtab-partial-own` | GT7 and two GT1 ticked | GT7 is sent for Other emails only; the log has no own-guide or mail canary | GM-36, GM-37 | R-GM-22, R-GM-26 | typed at `gmail-gtab-first-open`, then Fetch |
| `gmail-gtab-interrupt` | Trigger: Stop, app close, AI off, Claude disconnect, account refused with the key echoed; when: between services, or with a service partway through its read | Every guide stored before it is kept once after a restart:<br>• the one in progress fails as stopped<br>• the key canary is nowhere | GM-37 | R-GM-25, R-GM-235 | stored in `gmail-gtab-running`, then the trigger and a restart |
| `gmail-gtab-edit-then-run` | A found guide edited with the edited-found-guide canary, saved, the app restarted; then a run of the rest | Now my guide, with the found sources as its first version's; the found copy gone; the canary in no request | GM-38 | R-GM-26 | typed at `gmail-gtab-review`, then Save, restart, Fetch |
| `gmail-gtab-tab-discard` | Discard Found on a tab with Mine, Ours, and Found; with Ours and Found; with Found only; then restart and Export | Only the found guide goes:<br>• Mine and Ours whole<br>• the export holds the rest with their marks and no discarded marker | GM-38 | R-GM-23, R-GM-235 | typed at `gmail-gtab-review`, then Discard, restart, Export |
| `gmail-gtab-bulk-discard` | All of the newer run ticked, plus one row of the older; Discard confirmed | Asks with that count; exactly those go, also after a restart; their services are back in Find new; the rest unchanged | GM-40 | R-GM-235 | typed at `gmail-gtab-review`, then Discard |
| `gmail-gtab-bulk-edit` | Three ticked: Save and next, Skip, Back, Stop editing | The first is my own guide with its sources; the other two unchanged in Review; nothing saved twice | GM-40 | none | typed at `gmail-gtab-review`, then Edit |
