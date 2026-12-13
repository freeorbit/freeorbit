# Uplink test data: Guides tab, cases

Part of [the Guides tab's test data](README.md).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-83 | Trust | craft | The Claude stub serves pages on the service's domain, a subdomain, another site, and a refused page, and logs the domains each request allows | GM-29, GM-37 | 2026-11-13 |
| R-GM-235 | State | craft | Each found guide the Claude stub writes carries its dataset marker.<br>• After a restart the stored guides are matched to the stub's log by it<br>• So a check finds any found guide lost, doubled, or changed | GM-37, GM-38, GM-40, GM-39 | 2026-11-16 |
| R-GM-86 | Shipping | craft | GM-41 runs only in a developer build; the everyday bundle and bindings are checked for its absence (`tools/check/dev-catalog.test.mjs`) | GM-41 | 2026-11-17 |
| R-GM-238 | Shipping | safety | GM-41's tests give the scanned row canaries.<br>• Counts, kinds, mail dates, addresses, mail-only domains<br>• Its unsubscribe link, and a flag reason<br>• No written file holds any of them, added alone or with others | GM-41 | 2026-11-22 |
| R-GM-239 | Shipping | safety | GM-41's write tests seed the picked folder.<br>• Files of ticked and unticked services, plus one other file<br>• Closing a preview, for one or several, changes none<br>• Write changes only the ticked services' files<br>• A file failing its check stays; no partial file is left | GM-41 | 2026-11-22 |

## Input classes

Relies on the `guide-link` classes in [formats.md](../formats.md#input-classes), and the App's `claude-reply` classes. Here a failing link means the whole guide is not kept, and a refusal echoing the key stops the run and keeps the guides already found (R-GM-25, R-GM-59).

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `gtab-first-ticks` | The next would pass the cap | Cap $5.00. By score: $2.00, $2.50, $0.90, $0.10 | The first two ticked; the $0.90 and the $0.10 not, though the $0.10 would fit | GM-36 | none |
| `gtab-first-ticks` | Other services above key ones | Unsorted 9 and Shopping 8 above Finance 4 and Work 3, the cap fitting two; a list of only Shopping and Unsorted | Finance and Work ticked by score; every Other service unticked and folded; with no key row, nothing ticked and $0.00 | GM-36 | none |
| `gtab-first-ticks` | Held, or only mail I wrote | At the top: done, skipped, delete account instead; only mail I wrote to a person; the same with the assistant's no or unsure | Each unticked, in its place; held rows say why; ticking goes on below them | GM-36 | none |
| `gtab-first-ticks` | Only mail I wrote, and it counts | Written to `support@` or `claims@`; the assistant's yes | Ticked by its score, like any other | GM-36 | none |
| `gtab-first-ticks` | Tasks changed before any tick | Cap $5.00 fits two as the tasks start; Delete account turned on, so it fits one; then off again | The first ticks are redone to the cap by score each time; once a tick changes, the ticks stay | GM-36 | none |
| `gtab-run-tasks` | As they start | First open; one GT1, and a Shopping service under Other services that I tick; picks untouched | Change email for both; Other emails for the GT1 only; Delete account for neither; the estimate and the confirmation agree | GM-36, GM-37 | none |
| `gtab-run-tasks` | Delete account on | Turned on from the start; turned on where one row already added it | Asked once for every ticked service but Newsletters; the estimate rises by each one's share; the confirmation names it | GM-36, GM-37 | none |
| `gtab-run-tasks` | A task off | Other emails off; Change email off | Asked for no ticked service; the estimate falls by its share; the confirmation names only what is left | GM-36, GM-37 | none |
| `gtab-run-tasks` | Nothing left to ask | All three off; Change email off with only Shopping ticked; Other emails off with GT7 ticked | The service is not listed, not sent, and not in the estimate (G-GM-38) | GM-36, GM-37 | none |
| `gtab-run-tasks` | On where the category does not ask it | Other emails on, a Shopping service ticked | Not asked for the Shopping service: a pick follows the category (G-GM-39) | GM-36 | none |
| `gtab-run-tasks` | A row's own task, the run's off | Delete account added on one row, the run's off; an added task (GM-31) on GT8's Newsletters row | Both still asked and counted (G-GM-40) | GM-36 | none |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `gmail-gtab-partial-own` | GT7 and two GT1 ticked.<br>• Run tasks: as they start, or Delete account on | GT7 is sent for Other emails, and Delete account when picked; never Change email.<br>• Each GT1 for exactly the tasks picked<br>• The confirmation names the same tasks<br>• The log has no own-guide or mail canary | GM-36, GM-37 | R-GM-22, R-GM-26 | typed at `gmail-gtab-first-open`, then pick tasks, Fetch |
| `gmail-gtab-interrupt` | Run: Find new or Check existing.<br>• Trigger: Stop, app close, AI off, Claude disconnect, account refused with the key echoed<br>• When: between services, or partway through a read | Every guide stored before it is kept once after a restart:<br>• the one in progress fails as stopped<br>• in a check it keeps its old guide, date, and flag<br>• the key canary is nowhere | GM-37, GM-39 | R-GM-25, R-GM-235 | stored in `gmail-gtab-running` or a check run from `gmail-gtab-check-confirm`, then the trigger and a restart |
| `gmail-gtab-edit-then-run` | A found guide edited with the edited-found-guide canary, saved, the app restarted; then a run of the rest | Now my guide, with the found sources as its first version's; the found copy gone; the canary in no request | GM-38 | R-GM-26 | typed at `gmail-gtab-review`, then Save, restart, Fetch |
| `gmail-gtab-tab-discard` | Discard Found on a tab with Mine, Ours, and Found; with Ours and Found; with Found only; then restart and Export | Only the found guide goes:<br>• Mine and Ours whole<br>• the export holds the rest with their marks and no discarded marker | GM-38 | R-GM-23, R-GM-235 | typed at `gmail-gtab-review`, then Discard, restart, Export |
| `gmail-gtab-bulk-discard` | All of the newer run ticked, plus one row of the older; Discard confirmed | Asks with that count; exactly those go, also after a restart; their services are back in Find new; the rest unchanged | GM-40 | R-GM-235 | typed at `gmail-gtab-review`, then Discard |
| `gmail-gtab-bulk-edit` | Three ticked: Save and next, Skip, Back, Stop editing | The first is my own guide with its sources; the other two unchanged in Review; nothing saved twice | GM-40 | none | typed at `gmail-gtab-review`, then Edit |
| `gmail-gtab-check-sent` | GT12, GT14, GT15, and GT16 ticked on Check existing | Each request holds the name, domains, and task names.<br>• Also the current sections, and why they may be stale<br>• No flag-reason, own-guide, edited-found, or mail canary | GM-39 | R-GM-22, R-GM-26 | typed at `gmail-gtab-check-open`, then Fetch |
| `gmail-gtab-check-answer` | Answer: still matches, steps changed, a reply failing the link checks, a cut-off reply; guide: stale ours, stale checked found, flagged ours; then restart | Still matches: same sections, new date and sources.<br>• Then the flag is gone, with no "updated" note<br>• Changed: one new found guide, not checked; flag gone<br>• Then any older found guide is gone; ours and mine whole<br>• Failed: guide, date, sources, and flag as before<br>• Then the service says why<br>• The same after a restart, matched by marker | GM-39 | R-GM-235 | typed at `gmail-gtab-check-open`, then Fetch and restart |
| `gmail-gtab-ship-batch` | Ticked: new, changed, date only, side panel.<br>• New: the GT1 the catalog lacks<br>• Changed: GT10, and GT18's case one<br>• Date only: GT18's, brought back; side panel: GT19<br>• The moved GT1 stays unticked though its file differs<br>• Ending: close after opening one file, or Write all; then restart | Closed: every file in the copy as it was, byte for byte.<br>• Written: only the ticked files change<br>• Each with the bytes of adding it alone<br>• The unticked file and the README unchanged<br>• No file holds a mail canary or a mail-only domain<br>• After restart, the written services are not listed | GM-41 | R-GM-238, R-GM-239 | typed at `gmail-gtab-ship-list`, then Add, then close or Write |
| `gmail-gtab-ship-check-fail` | Three ticked; one's file fails its check (D-GM-177).<br>• Not valid catalog text<br>• Read-only<br>• A link fails the https and own-domain checks<br>• Changed on disk after the preview opened | The other two are written whole.<br>• The failing one is named with why<br>• Its file is as before, byte for byte<br>• No partial or temporary file is left | GM-41 | R-GM-239 | stored in `gmail-gtab-ship-list`, then Add, then Write all |
| `gmail-gtab-ship-panel-edited` | GT19's guide edited again (D-GM-176).<br>• Its steps change, and a step gains a link<br>• One source is removed<br>• A restart between Save, the edit, and Add | The preview says it was edited since found.<br>• Sources: the ones still in the guide, by marker<br>• The added link is not a source<br>• Checked date 2026-11-11, the day of Save | GM-41 | R-GM-29 | typed at `gmail-gtab-ship-list`, then Edit, Save, restart, then Add |
