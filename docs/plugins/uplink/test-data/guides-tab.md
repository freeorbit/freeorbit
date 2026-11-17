# Uplink test data: Guides tab

Flows: Find guides in bulk
Covers: GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41

Redrawn lean for 37b on 2026-11-16 (D-WF-101): beyond the stories' own lines, only leak and loss guards. GM-41 keeps its rules here; its data is the plugin tests' synthetic `.test` services, drawn lean for 37d (D-GM-138).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-83 | Trust | craft | The Claude stub serves pages on the service's domain, a subdomain, another site, and a refused page, and logs the domains each request allows | GM-29, GM-37 | 2026-11-13 |
| R-GM-235 | State | craft | Each found guide the Claude stub writes carries its dataset marker.<br>• After a restart the stored guides are matched to the stub's log by it<br>• So a check finds any found guide lost, doubled, or changed | GM-37, GM-38, GM-40, GM-39 | 2026-11-16 |
| R-GM-86 | Shipping | craft | GM-41 runs only in a developer build; the everyday bundle and bindings are checked for its absence (`tools/check/dev-catalog.test.mjs`) | GM-41 | 2026-11-17 |
| R-GM-238 | Shipping | safety | GM-41's tests give the scanned row canary counts, kinds, mail dates, addresses, and mail-only domains; no written file holds any of them | GM-41 | 2026-11-17 |
| R-GM-239 | Shipping | safety | GM-41's write test seeds the picked folder with two service files; the preview changes neither, and Write replaces only its own | GM-41 | 2026-11-17 |

## Datasets

### DS-GM-40. Guides runs over the shared archive

Covers: GM-35, GM-36, GM-37, GM-38, GM-39, GM-40
Starts from: `gmail-gtab-first-open`, `gmail-gtab-no-claude`, `gmail-gtab-confirm`, `gmail-gtab-running`, `gmail-gtab-stopped`, `gmail-gtab-refused`, `gmail-gtab-cap-reached`, `gmail-gtab-review`, `gmail-gtab-check-open`, `gmail-gtab-check-confirm`

| Part | Value |
| --- | --- |
| Seed and archive | DS-GM-23's archive, seed, and `small` profile; no new mailbox or persona |
| Fixed today | 2026-11-13 in Australia/Sydney, as formats.md gives.<br>• The `gmail-gtab-check-` states open on 2027-11-13, a year after our shipped guides were checked<br>• So GT12 to GT17's dates there fall a year later than written |
| Stand-ins | The Claude stub (R-GM-83) on loopback (R-GM-31), logging each request (R-GM-32), with the fake key (R-GM-30) |
| Markers | Stub pages and the guides it writes carry DS-GM-40's own `DLPH-` range, after DS-GM-39's (R-GM-29) |
| Canaries | DS-GM-23's mail canaries, plus the Claude-key, own-guide, edited-found-guide, and flag-reason canaries (R-GM-21) |
| Where canaries may show | Key: nowhere after save.<br>• Own guide and edited found guide: on screen and in an export<br>• Neither in a stub request<br>• Mail: never on the tab, the confirmation, or a request<br>• Flag reason: on screen on its guide only<br>• Never in a stub request or an export (D-GM-128) |
| Counts | `small` only: 21 services in the roles below. `typical` and `large` are not run here |
| Checked in | The stub's request log, the stored guides after a restart, the export, and the Check existing list |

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
| GT12 Ours checked 2025-10-02; the stub answers still matches | 1 | Listed "Ours, checked Oct 2025"; sections unchanged, date and sources new, no "updated" note |
| GT13 Ours checked 2025-11-12, flagged with no reason; another checked 2025-11-13 | 2 | First listed as flagged; after I remove the flag it stays listed, as stale; second not stale yet |
| GT14 A found guide I checked on 2025-09-20, current ours behind it; the stub answers steps changed | 1 | New found guide, not checked, replaces it; ours stays behind the switch |
| GT15 Ours flagged with the flag-reason canary | 1 | Listed as flagged; the reason in no request; the answer clears the flag; after I remove the flag it is listed only if stale |
| GT16 My own guide on Change email over ours checked 2025-06-01 | 1 | Mine and ours behind it not listed (G-GM-09, D-GM-129); the own-guide canary in no request |
| GT17 A found guide not checked yet, flagged | 1 | Stays in Review; not in Check existing |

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
| `gmail-gtab-check-open` | DS-GM-40 imported and scanned on 2026-11-13, AI on, Claude connected to the stub:<br>• GT12 to GT17's guides and checked dates in place<br>• GT15 and GT17 flagged with the flag-reason canary<br>• Check existing open, ticks untouched |
| `gmail-gtab-check-confirm` | `gmail-gtab-check-open`, default ticks, Fetch pressed; the confirmation is open with the cap last used, $5.00 if none |

## Input classes

Relies on the `guide-link` classes in [formats.md](formats.md#input-classes), and the App's `claude-reply` classes. Here a failing link means the whole guide is not kept, and a refusal echoing the key stops the run and keeps the guides already found (R-GM-25, R-GM-59).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `gmail-gtab-partial-own` | GT7 and two GT1 ticked | GT7 is sent for Other emails only; the log has no own-guide or mail canary | GM-36, GM-37 | R-GM-22, R-GM-26 | typed at `gmail-gtab-first-open`, then Fetch |
| `gmail-gtab-interrupt` | Run: Find new or Check existing.<br>• Trigger: Stop, app close, AI off, Claude disconnect, account refused with the key echoed<br>• When: between services, or partway through a read | Every guide stored before it is kept once after a restart:<br>• the one in progress fails as stopped<br>• in a check it keeps its old guide, date, and flag<br>• the key canary is nowhere | GM-37, GM-39 | R-GM-25, R-GM-235 | stored in `gmail-gtab-running` or a check run from `gmail-gtab-check-confirm`, then the trigger and a restart |
| `gmail-gtab-edit-then-run` | A found guide edited with the edited-found-guide canary, saved, the app restarted; then a run of the rest | Now my guide, with the found sources as its first version's; the found copy gone; the canary in no request | GM-38 | R-GM-26 | typed at `gmail-gtab-review`, then Save, restart, Fetch |
| `gmail-gtab-tab-discard` | Discard Found on a tab with Mine, Ours, and Found; with Ours and Found; with Found only; then restart and Export | Only the found guide goes:<br>• Mine and Ours whole<br>• the export holds the rest with their marks and no discarded marker | GM-38 | R-GM-23, R-GM-235 | typed at `gmail-gtab-review`, then Discard, restart, Export |
| `gmail-gtab-bulk-discard` | All of the newer run ticked, plus one row of the older; Discard confirmed | Asks with that count; exactly those go, also after a restart; their services are back in Find new; the rest unchanged | GM-40 | R-GM-235 | typed at `gmail-gtab-review`, then Discard |
| `gmail-gtab-bulk-edit` | Three ticked: Save and next, Skip, Back, Stop editing | The first is my own guide with its sources; the other two unchanged in Review; nothing saved twice | GM-40 | none | typed at `gmail-gtab-review`, then Edit |
| `gmail-gtab-check-sent` | GT12, GT14, GT15, and GT16 ticked on Check existing | Each request holds the name, domains, and task names.<br>• Also the current sections, and why they may be stale<br>• No flag-reason, own-guide, edited-found, or mail canary | GM-39 | R-GM-22, R-GM-26 | typed at `gmail-gtab-check-open`, then Fetch |
| `gmail-gtab-check-answer` | Answer: still matches, steps changed, a reply failing the link checks, a cut-off reply; guide: stale ours, stale checked found, flagged ours; then restart | Still matches: same sections, new date and sources.<br>• Then the flag is gone, with no "updated" note<br>• Changed: one new found guide, not checked; flag gone<br>• Then any older found guide is gone; ours and mine whole<br>• Failed: guide, date, sources, and flag as before<br>• Then the service says why<br>• The same after a restart, matched by marker | GM-39 | R-GM-235 | typed at `gmail-gtab-check-open`, then Fetch and restart |
