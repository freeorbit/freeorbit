# Review findings

Last reviewed: 9c84f46 on 2026-11-05, diff, plus uncommitted changes.
Deep reviewed: 4d59535 on 2026-11-05.
Deferred: none.

## Light runs

Runs where Sonnet ran both blind passes and Opus verified. The next deep run covers them and clears this table.

| Range | Date | Mode |
| --- | --- | --- |
| `4d59535..9c84f46` and uncommitted | 2026-11-05 | diff |

Rubric: [code-standards.md](../workflow/code-standards.md). Process: the `code-review-ledger` skill.

Findings from the `code-reviewer` agent, with Ken's verdict on each one. Only the skill writes this file. A finding keeps its ID for good.

Three groups, by what is left to do:

- **Open**: still needs work. Statuses proposed, accepted, deferred.
- **Fixed, waiting for review**: the fix is in, and the next review checks it is gone. Status fixed. The review moves it to Closed as verified, or back to Open as accepted if it is still there.
- **Closed**: nothing left to do, kept so it is not raised again. Statuses verified, rejected, accepted-risk, superseded. Its row and its details are in [review-findings-closed.md](review-findings-closed.md), so this file holds only what is left to do. Prefixes: `SEC-` code security, `DEP-` dependency advisory, `ARCH-` boundary or dependency rule, `MOD-` modularity and size, `NAME-` naming, `CMT-` comments, `STD-` a proposed standard.

## Summary

### Open

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [E2E-021](#e2e-021) | Info | accepted | The scenarios use the real shipped company list, not the spec's test list | downlink scenarios |
| [E2E-020](#e2e-020) | Low | accepted | Copy the letter fails with a raw browser error, and the long letter's draft does not open | dr-requests-send |
| [E2E-019](#e2e-019) | Low | accepted | A double full stop, and Write a reminder shown twice | dr-requests-letter, dr-requests-extended |
| [E2E-018](#e2e-018) | Low | accepted | Nothing is ticked on Ask, though the frame ticks A copy | dr-requests-ask |
| [E2E-017](#e2e-017) | Low | accepted | A company already on the list cannot be opened from the search | dr-prepare-companies |
| [E2E-016](#e2e-016) | Low | accepted | A 500-character name runs under Edit and Remove, and the Saved line runs past the card | dr-prepare-companies-list |
| [E2E-015](#e2e-015) | Low | accepted | A quoted local-part email is refused | dr-prepare-add |
| [E2E-014](#e2e-014) | Low | accepted | An http:// form address is accepted though the message says a web address starts with https:// | dr-prepare-add |
| [E2E-013](#e2e-013) | Low | accepted | The Requests header says "Nothing needs you" while a check is due | Requests header |
| [E2E-012](#e2e-012) | Low | accepted | A paused request's history still says "Due 2 Apr" | dr-requests-id |
| [E2E-011](#e2e-011) | Low | accepted | No way to record a second ID request while paused | dr-requests-id |
| [E2E-010](#e2e-010) | Low | accepted | The letter does not carry today's date | dr-requests-letter |
| [E2E-009](#e2e-009) | Low | accepted | The complaint leaves out the refusal reason, and says "you hold" to the regulator | dr-requests-complaint |
| [E2E-008](#e2e-008) | Low | accepted | The reminder has no date when marked sent, and its letter omits the due date | dr-requests-reminder |
| [E2E-007](#e2e-007) | Medium | accepted | A noted reference is not carried into the reminder | dr-requests-reminder |
| [E2E-006](#e2e-006) | Medium | accepted | The too-far reply is dated today with no date field, and can be marked twice | dr-requests-id-reply |
| [E2E-005](#e2e-005) | Medium | accepted | A proof date before the ID request is accepted, and the request stays paused | dr-requests-id |
| [E2E-004](#e2e-004) | Medium | accepted | A late request answered in part is not counted or listed as late | Overview and Requests header |
| [E2E-003](#e2e-003) | Medium | accepted | Letter edits are lost when the user leaves the letter step any way but Next | dr-requests-letter |
| [MOD-071](#mod-071) | Low | deferred | FollowStep holds two screens, and RequestPanel holds the path | plugins/downlink/ui/src/pages/requests/follow/FollowStep.tsx:35 |
| [DEP-010](#dep-010) | Info | deferred | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [MOD-051](#mod-051) | Low | deferred | A new plugin in test data also touches the stamp list and writes four stub entry points | tools/testdata/src/stamp.rs:16 |
| [MOD-043](#mod-043) | Low | deferred | tools/catalog/src has 20 files of three kinds | tools/catalog/src/check.rs:1 |
| [MOD-044](#mod-044) | Low | deferred | The catalog TUI's app.rs is 898 lines and holds four jobs | tools/catalog/src/tui/app.rs:1 |
| [NAME-004](#name-004) | Low | accepted | Ask has four meanings in the assistant code | crates/core/src/ai/proposal.rs:71 |
| [MOD-054](#mod-054) | Low | deferred | FinishRetire holds three screens in one 142-line body | plugins/uplink/ui/src/pages/finish/FinishRetire.tsx:12 |
| [MOD-046](#mod-046) | Low | deferred | Settings keeps Appearance and Storage inline while its other groups are their own files | apps/desktop/src/routes/settings/Settings.tsx:92 |
| [MOD-041](#mod-041) | Low | deferred | copy_pass is 136 lines | plugins/uplink/backend/src/moving/copy/run.rs:41 |
| [MOD-042](#mod-042) | Low | deferred | Prepare and Move are over the line | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:43 |
| [ARCH-008](#arch-008) | Medium | deferred | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [SEC-007](#sec-007) | Low | deferred | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |

### Fixed, waiting for review

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [E2E-001](#e2e-001) | Low | fixed | Export gives no sign that the file was saved | dr-requests-ask, Export |
| [ERR-014](#err-014) | Low | fixed | RemoveDialog shows no way out when the removal lookup fails | plugins/downlink/ui/src/pages/records/RemoveDialog.tsx:25 |
| [MOD-073](#mod-073) | Low | fixed | csv_cell is copied from Uplink, and the copies already differ | plugins/downlink/backend/src/export.rs:207 |
| [CMT-018](#cmt-018) | Info | fixed | A test-data stub names chunk 28, which is done | tools/testdata/src/downlink/mod.rs:34 |
| [CMT-017](#cmt-017) | Low | fixed | Store helpers and the downlink Overview lack their comment | plugins/downlink/backend/src/requests/store.rs:32 |
| [MOD-072](#mod-072) | Low | fixed | follow.rs repeats the event insert and the name fallback | plugins/downlink/backend/src/requests/follow.rs:444 |
| [TEST-007](#test-007) | Low | fixed | Where a sent request opens, and the path's statuses, have no test | plugins/downlink/ui/src/pages/requests/RequestPanel.tsx:28 |
| [MOD-070](#mod-070) | Low | fixed | view::request and mark are over the function limit | plugins/downlink/backend/src/requests/view.rs:343 |
| [ERR-013](#err-013) | Low | fixed | The close dialog's default check has no error path, and its label repeats the six months | plugins/downlink/ui/src/pages/requests/follow/CloseDialog.tsx:36 |
| [ERR-012](#err-012) | Low | fixed | Close and Check again write in several steps, not one | plugins/downlink/backend/src/requests/follow.rs:487 |
| [MOD-069](#mod-069) | Low | fixed | The list and overview work out the reminder and complaint rules again, and disagree with Rust | plugins/downlink/ui/src/pages/requests/follow/followLines.ts:17 |
| [MOD-060](#mod-060) | Low | fixed | The UI works out a request's status rules again, and picks the last answer in a different order from Rust | plugins/downlink/ui/src/pages/requests/DueBox.tsx:59 |
| [UI-009](#ui-009) | Medium | fixed | An answer marked on a request kept by hand always reads "Answered in part" | plugins/downlink/backend/src/requests/view.rs:229 |
| [MOD-065](#mod-065) | Low | fixed | requests/ has 18 code files, and the Wait pieces form a group | plugins/downlink/ui/src/pages/requests |

## Open

### E2E-021

**The scenarios use the real shipped company list, not the spec's test list**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Info |
| Confidence | High |
| Rule | D3, D4, D6 |
| Note | Replayed 2026-11-05. Replay: `downlink-residence-set › … type "Search the list of companies" kettle` The Info is a question for Ken, not a fault. |
| Found | 2026-11-05 |
| Evidence | "kettle" finds nothing, and the picked companies are 123Greetings.com Inc., 1plusX GmbH, and IONOS Cloud Ltd., not the spec's Bright Kettle, Zalando, and Fjordline. |
| Why it matters | D3's search counts and D6's companies cannot be checked as written. |
| Suggestion | Say in test-data.md which list the scenarios use, or seed the spec's list. |
| Decision | Accept: a designer refresh says D3 and D6 run on the shipped list, 2026-11-05. |

### E2E-020

**Copy the letter fails with a raw browser error, and the long letter's draft does not open**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | DR-08, L1, L3 |
| Note | Replayed 2026-11-05. Replay: `downlink-letter-drafted › click "Bright Kettle" › click "Next: send it" › click "Copy the letter"` |
| Found | 2026-11-05 |
| Evidence | "The request is not allowed by the user agent or the platform…" after Copy the letter. The copy may fail only because a script drives the window, but the long-letter draft then opens nothing. |
| Why it matters | When the copy fails, the user gets no draft and no plain next step. |
| Suggestion | Open the subject-only draft even if the copy fails, and say plainly what happened. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-019

**A double full stop, and Write a reminder shown twice**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | Wording |
| Note | Replayed 2026-11-05. Replay: `downlink-deadlines › click "Dune Insurance" › click "Go to Wait"` |
| Found | 2026-11-05 |
| Evidence | The help says "filled in for 123Greetings.com Inc.."; Dune Insurance at Wait shows two "Write a reminder" buttons. |
| Why it matters | Rough edges a user notices. |
| Suggestion | Drop the doubled stop and the second button. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-018

**Nothing is ticked on Ask, though the frame ticks A copy**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-06, dr-requests-ask |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › click "1plusX GmbH"` |
| Found | 2026-11-05 |
| Evidence | 1plusX GmbH opens with no checkbox ticked; "A copy of my data" is only marked "Suggested first". |
| Why it matters | The app differs from its frame, and Write the letter needs a tick first. |
| Suggestion | Tick A copy by default, or change the frame. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-017

**A company already on the list cannot be opened from the search**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-03: opens it, with a line saying it is already there |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › type "Search the list of companies" 123greetings › click "On your list"` |
| Found | 2026-11-05 |
| Evidence | Clicking "On your list" on 123Greetings.com Inc. does nothing, and no line says it is there. |
| Why it matters | The user cannot jump to the company they already have. |
| Suggestion | Open it, with the "already there" line. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-016

**A 500-character name runs under Edit and Remove, and the Saved line runs past the card**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | APP-25, C13 |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › … add a 500-character name` |
| Found | 2026-11-05 |
| Evidence | The long name overlaps the buttons, and "Saved AAAA…" runs off the card. |
| Why it matters | The buttons are hard to read and the note is cut off. |
| Suggestion | Wrap or cut long names, and limit the length. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-015

**A quoted local-part email is refused**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-04, C5 (valid per RFC 5322) |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › … › type privacy@company.example '"data protection"@quillpost.test'` |
| Found | 2026-11-05 |
| Evidence | "data protection"@quillpost.test shows "This is not an email address." |
| Why it matters | A valid but rare address cannot be added. |
| Suggestion | Accept it, or note in C5 that it is not supported. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-014

**An http:// form address is accepted though the message says a web address starts with https://**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-04, C7 |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › click "Add one that is not listed" › type https:// http://…` |
| Found | 2026-11-05 |
| Evidence | http://brightkettle.test/privacy shows no message and Add stays active; a bare domain gets "It starts with https://". |
| Why it matters | The check and its own words disagree. |
| Suggestion | Refuse http://, or warn, and make the text match. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-013

**The Requests header says "Nothing needs you" while a check is due**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-01, DR-15 |
| Note | Replayed 2026-11-05. Replay: `downlink-closed-check-due › go #/plugins/downlink/requests` |
| Found | 2026-11-05 |
| Evidence | On downlink-closed-check-due the header reads "Nothing needs you" while the overview lists the check as due. |
| Why it matters | Mixed signals about what to do next. |
| Suggestion | Count a due check, and a suggested complaint, as needing the user. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-012

**A paused request's history still says "Due 2 Apr"**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | D9: neither shows a due date counted from the sent date |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry"` |
| Found | 2026-11-05 |
| Evidence | Lumen Ferry's first history line reads "Sent by email. Due 2 Apr." while paused. |
| Why it matters | A person may read a passed date as the live deadline. |
| Suggestion | Qualify it once ID is asked, such as "was due 2 Apr, paused". |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-011

**No way to record a second ID request while paused**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | D9 T16, DR-11 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry"` |
| Found | 2026-11-05 |
| Evidence | While waiting on ID the only mark is "Mark proof sent". |
| Why it matters | A second ask from the company cannot be recorded. |
| Suggestion | Allow another ID request mark while paused. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-010

**The letter does not carry today's date**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-07: today's date filled in |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › click "123Greetings.com Inc." › click "A copy of my data" › click "Write the letter"` |
| Found | 2026-11-05 |
| Evidence | The letter holds "15 June 2026" (the deadline) but not 14 May 2026. |
| Why it matters | The letter does not say when it was written. |
| Suggestion | Add the date, or change DR-07. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-009

**The complaint leaves out the refusal reason, and says "you hold" to the regulator**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-13: what went wrong |
| Note | Replayed 2026-11-05. Replay: `downlink-wait-mixed › click Quillfeed › click "Write the complaint"` |
| Found | 2026-11-05 |
| Evidence | Quillfeed's complaint lacks "cannot identify you" and says "personal data you hold about me". |
| Why it matters | The regulator does not see why it was refused, and the wording points at the wrong party. |
| Suggestion | Include the reason, and say the company holds the data. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-008

**The reminder has no date when marked sent, and its letter omits the due date**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | High |
| Rule | DR-12 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Kestrel Bank" › click "Write a reminder"` |
| Found | 2026-11-05 |
| Evidence | No date field on Mark reminder sent; Kestrel's reminder does not name the due date 1 May. |
| Why it matters | An earlier reminder is dated wrong, and the letter lacks a line DR-12 asks for. |
| Suggestion | A date field, and the due date in the letter. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-007

**A noted reference is not carried into the reminder**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Medium |
| Confidence | High |
| Rule | DR-10: later letters to that company include it |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Kestrel Bank" › click "Write a reminder"` |
| Found | 2026-11-05 |
| Evidence | Kestrel Bank's reference TEST-REF-88123 is not in its reminder letter. |
| Why it matters | The company cannot match the reminder to its case. |
| Suggestion | Put the reference in the reminder and the complaint. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-006

**The too-far reply is dated today with no date field, and can be marked twice**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Medium |
| Confidence | High |
| Rule | DR-10, D9 R9 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry" › click "Write that reply" › click "Mark reply sent" ×2` |
| Found | 2026-11-05 |
| Evidence | There is no date field, and two clicks on Mark reply sent add the line twice on 14 May. |
| Why it matters | A reply sent earlier cannot be dated, and a double click makes a false history. |
| Suggestion | A date field defaulting to today, and no second mark of the same reply. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-005

**A proof date before the ID request is accepted, and the request stays paused**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Medium |
| Confidence | High |
| Rule | DR-11 |
| Note | Replayed 2026-11-05. Replay: `downlink-history-paths › click "Lumen Ferry" › proof-on 2026-03-05 › click "Mark proof sent"` |
| Found | 2026-11-05 |
| Evidence | Proof on 5 Mar, before the ID request of 9 Mar, is accepted as "Proof sent. The deadline started again." while the status stays "Paused for ID". |
| Why it matters | The history contradicts itself and the deadline never restarts. |
| Suggestion | Refuse a proof date before the ID request, as a date before sending is refused. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-004

**A late request answered in part is not counted or listed as late**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Medium |
| Confidence | High |
| Rule | DR-01, D12 O3 |
| Note | Replayed 2026-11-05. Replay: `downlink-mixed-overview › go #/plugins/downlink/requests` |
| Found | 2026-11-05 |
| Evidence | Kestrel Bank, due 1 May and answered in part on 20 Apr, is not late on 14 May: the header reads "2 late · 3 due in 7 days · 2 not sent". |
| Why it matters | A company 13 days past its date is missing from Late and due soon. |
| Suggestion | Count and list it as late, as D12 says. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### E2E-003

**Letter edits are lost when the user leaves the letter step any way but Next**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Medium |
| Confidence | High |
| Rule | DR-07 |
| Note | Replayed 2026-11-05. Replay: `downlink-companies-picked › click "123Greetings.com Inc." › click "A copy of my data" › click "Write the letter" › type "The letter" … › click "1plusX GmbH" › click "123Greetings.com Inc."` |
| Found | 2026-11-05 |
| Evidence | An edit typed in the letter (DLCANARY-D6-2) was gone after opening another company and coming back; the letter showed the template again. |
| Why it matters | Leaving to look at another company loses the user's words without a warning. |
| Suggestion | Keep the letter as it is typed, as the detail fields are. |
| Decision | Accept, fix in one Downlink fix session, 2026-11-05. |

### MOD-071

**FollowStep holds two screens, and RequestPanel holds the path**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | Confidence would be settled by Ken's view on two modes in one component, as ForwardMail was. |
| Found | 2026-11-05 |
| Evidence | `FollowStep.tsx:35-218` is 183 lines: shared state, four handlers, the reminder screen (`:116-151`) and the complaint screen (`:153-217`), sharing only `letter` and `copy`. `RequestPanel.tsx:68-213` is 145 lines, and the path `<ol>` (`:132-162`) has its own target logic (`:112-119`). |
| Why it matters | To change the complaint screen a reader has to hold the reminder's draft and mail state too. |
| Suggestion | Split into `ReminderStep` and `ComplaintStep` around a shared letter editor, and move the path to `RequestPath`. |
| Decision | Defer: split when one of the screens next changes, 2026-11-05. |

### DEP-010

**More packages behind their newest release, beyond DEP-007's list**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Info |
| Confidence | High |
| Rule | SEC-DEP |
| Note | 2026-11-03: zip is locked at 9.1.3 with 9.3.0 out (was 9.2.2), and rustls 0.23.46 sits beside 0.24.0-dev.2, a dev release that does not count. No advisory. direct-outdated.txt:5, :14. 2026-11-05 at 4d59535: psl locked at 2.1.245 with 2.1.247 out; @vitejs/plugin-react 6.1.2 to 6.2.1; zip 9.1.3 to 9.3.0 and quick-xml 0.41.0 to 0.42.0 still behind. No advisory. |
| Found | 2026-11-02 at fa95b45 |
| Evidence | `direct-outdated.txt`: quick-xml 0.41.0 to 0.42.0, zip 9.1.3 to 9.2.2, psl 2.1.245 to 2.1.246, sha2 0.10.9 to 0.11.1. `pnpm-outdated.json`: @tauri-apps/plugin-dialog and lucide-react. None has an advisory. |
| Why it matters | No fix asked for. quick-xml and zip parse untrusted archives, and both had advisories before. |
| Suggestion | None required. Take them at the next dependency pass. |
| Decision | Defer to the next dependency pass, 2026-11-02. |

### MOD-051

**A new plugin in test data also touches the stamp list and writes four stub entry points**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-ADD |
| Note | 2026-11-05: chunk 30 adds scenario_today, another field every plugin row writes (tools/testdata/src/lib.rs:62). |
| Found | 2026-11-04 |
| Evidence | `stamp.rs` keeps its own plugin list apart from the registry. `downlink/mod.rs` writes `generate`, `write_fixtures`, `shape_check`, and `choose_archive` only to return `Err`, because `TestDataPlugin` requires them. |
| Why it matters | `project-structure.md` says a new plugin adds one registry row. |
| Suggestion | Carry the stamp values on `TestDataPlugin`, and make the archive, fixture, and profile entry points `Option<fn>`. |
| Decision | Defer, 2026-11-05 |

### MOD-043

**tools/catalog/src has 20 files of three kinds**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | 2026-11-05: now plugins/uplink/tools/catalog/src, 21 code files. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | 20 direct code files. check.rs next to checks.rs is a real trap for a reader. |
| Why it matters | A reader cannot tell a command from shared plumbing. |
| Suggestion | Group the commands in a commands folder. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### MOD-044

**The catalog TUI's app.rs is 898 lines and holds four jobs**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-SIZE |
| Note | Fixed 2026-11-03 at chunk 25 end, in the commit after 07595ee. 2026-11-03: split into picker.rs, mouse.rs, review.rs and work.rs, but tui/app.rs is 602 lines, just over the 600 flag. The ticks (:520-543) and typing (:544-595) could go into one more impl App file. 2026-11-05: now plugins/uplink/tools/catalog/src/tui/app.rs, 602 lines, still over 600. |
| Found | 2026-11-03 |
| Evidence | `tools/catalog/src/tui/app.rs` is 898 lines, over the 600 flag. It holds the file picker (`:61-117`, `picker_key` at `:847-882`), the mouse (`:525-592`), the model and apply steps (`:418-481`), and the screen state with its keys. `tools/catalog/tests/tui.rs` tests it through `App::new`. |
| Why it matters | A change to the picker, the mouse, or the work steps means reading the whole file. |
| Suggestion | Move the picker to `picker.rs` and the mouse to `mouse.rs`, each as its own `impl App` block, since `picker_key` changes `App`. Keep the state and keys in `app.rs`. |
| Decision | Defer, two lines over in a maintainer tool, 2026-11-03. |

### NAME-004

**Ask has four meanings in the assistant code**

| Field | Value |
| --- | --- |
| Status | accepted |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-NAME |
| Note | Fixed 2026-11-03, after the deep review at 14fa2e9. 2026-11-03: the type is ModelRequest (chat.rs:129), but proposal.rs:71, :86 and :107 still name the value ask, against the word list (project-structure.md:179). Fixed in chunk 19g, 2026-11-03. 2026-11-04: still present at crates/core/src/ai/chat.rs:421, fn ask for a model request. The proposal.rs lines are gone. Fixed in chunk 27's commit on downlink/chunk-27-residence, 2026-11-05. 2026-11-05: still present. actions.rs:140 names a ModelRequest closure `ask` (chat.rs:144), also in the test at chat.rs:469. |
| Found | 2026-11-03 at 14fa2e9 |
| Evidence | Ask (chat.rs:118), ProposalAsk (assistant.rs:31), ToolAsk and asking (types.rs:56, :65), PlannedTool.ask and ToolPermission::Ask. |
| Why it matters | A reader works out from context which is meant, in code that decides what is sent where. |
| Suggestion | Name the request ModelRequest, and add a line to the word list. |
| Decision | Accept, fix now in chunk 27, 2026-11-05 |

### MOD-054

**FinishRetire holds three screens in one 142-line body**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Found | 2026-11-04 |
| Evidence | `FinishRetire.tsx:12-154` renders the finished summary, the choice, and the delete confirmation. |
| Why it matters | A reader has to hold three states at once to change one. |
| Suggestion | Split into `Retired`, `RetireChoice`, and `RetireDialog`. |
| Decision | Defer, 2026-11-05 |

### MOD-046

**Settings keeps Appearance and Storage inline while its other groups are their own files**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Found | 2026-11-03 |
| Evidence | Settings at Settings.tsx:92 is 160 lines (structure.txt), in a 285-line file. Updates, Assistant, and Tool servers are their own components (:166, :218, :222). Appearance (:168-216) and Storage (:137-164) are inline. |
| Why it matters | A change to the look settings means reading the folder and backup state too, while the split already exists for the other groups. |
| Suggestion | Move Appearance to AppearanceGroup.tsx, with its constants and Segmented, and optionally Storage to StorageGroup.tsx. |
| Decision | Defer, split when Settings next changes for its own reason, 2026-11-03. |

### MOD-041

**copy_pass is 136 lines**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | 2026-11-03: the folder moved to plugins/uplink in chunk 19g. copy/run.rs:41-176 still present. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | run.rs:41-176 holds setup, a save closure, a 50-line copy_one closure, two source arms, and the finish. The ? at :142, :147, :161, and :164 skips a best-effort sign out. |
| Why it matters | A reader has to hold every closure capture at once. |
| Suggestion | Move copy_one into a small struct with a method for a message and one for a checkpoint. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### MOD-042

**Prepare and Move are over the line**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FUNC |
| Note | 2026-11-03: the folder moved to plugins/uplink in chunk 19g. Prepare.tsx:43-209 and Move.tsx:28-142 still over the line. |
| Found | 2026-11-03 at c2975d1 |
| Evidence | Prepare.tsx:44-208 is 165 lines, and Move.tsx:29-141 is 113. |
| Why it matters | Prepare holds loading, polling, five handlers, and the render. |
| Suggestion | Split Prepare by its sections, and move status logic into a pure helper. |
| Decision | Defer, 2026-11-03: do when those files next change. |

### ARCH-008

**The shell and core carry the Gmail plugin's guide wording**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Medium |
| Confidence | High |
| Rule | project-structure.md, apps/desktop and crates/core |
| Note | Reviewed 2026-11-03 at 14fa2e9, deep: evidence moved to panelNotes.ts:5 and ProposalCard.tsx:70-71. |
| Found | 2026-11-02 at b4dc2ec |
| Evidence | `ProposalCard.tsx:29` names `gm-accounts-ai` and GM-29, and the file has fixed plugin text at `:40`, `:87`, `:95`, `:105`, and `:113-114`. `proposal.rs:164` says "Confirm that this replaces your guide." `tool_server.rs:22` has `DEFAULT_TOOL_TEXT` about changing the email address. `AssistantPanel.tsx:264` falls back to "Ask about this move". `ToolServerRows.tsx:88` says "such as Find a guide". |
| Why it matters | A second plugin that uses proposals would show "Save as my guide", or the shell and core would need per-plugin branches. The rest of the panel already takes its words from the plugin. |
| Suggestion | Have the plugin supply the proposal's wording in `AssistantProposal`, the default tool text from the plugin or manifest, and a generic panel fallback. |
| Decision | Defer, 2026-11-02. |

### SEC-007

**The app's backup and data-folder commands take raw paths from the webview**

| Field | Value |
| --- | --- |
| Status | deferred |
| Severity | Low |
| Confidence | medium |
| Rule | SEC-PATH |
| Found | 2026-10-31 at f7e848e |
| Evidence | `apps/desktop/src-tauri/src/commands/data.rs:35`, `:47`, `:60`, and `:86` pass `Path::new(&path)` to core. `Core::back_up` writes `<path>.part` and renames it. No `innerHTML` sink exists, and the CSP allows no inline script. |
| Why it matters | A script-injection bug in the UI would become a file write. No such bug exists today. |
| Suggestion | Open these dialogs from Rust when SEC-003's later step is done. |
| Decision | Deferred, to go with the later step of SEC-003, 2026-10-31. |

## Fixed, waiting for review

### E2E-001

**Export gives no sign that the file was saved**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | DR-16: I can save every request to a file I choose |
| Note | Replay: `downlink-wait-mixed › go #/plugins/downlink/requests › set the save stub › click Export`. Replayed 2026-11-05. Fixed on downlink/export-saved-line: Export says "Saved <file>.", replayed. |
| Found | 2026-11-05 |
| Evidence | After Export in the toolbar, the page shows no "Saved" or "Exported" line and no file name, though the file is written. "Export first" in the remove dialog does change to "Exported". |
| Why it matters | The user cannot tell the save worked, or where the file went. |
| Suggestion | Show a short line after Export, such as "Saved Downlink requests.csv", as the dialog does. |
| Decision | Accept, fix now, 2026-11-05. |

### ERR-014

**RemoveDialog shows no way out when the removal lookup fails**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-ERR |
| Note | Fixed in the chunk 32 commit: a failed lookup shows the dialog with Keep it. |
| Found | 2026-11-05 |
| Evidence | When `downlinkRemoval` fails, the component renders only an inline `ErrorLine`. Neither `Companies.tsx` nor `RequestPanel.tsx` clears `removing` except through `onCancel` or `onRemoved`, so pressing Remove again does nothing. |
| Why it matters | After an error such as "That is no longer on your list." the removal state cannot be cleared until the panel unmounts. |
| Suggestion | On failure, show the dialog with Keep it and the error line, so `onCancel` is reachable. |
| Decision | Accept, fix now, 2026-11-05. |

### MOD-073

**csv_cell is copied from Uplink, and the copies already differ**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Verify found the `\r` drift, 2026-11-05. Fixed in the chunk 32 commit: Uplink guards a leading \r, with a test. |
| Found | 2026-11-05 |
| Evidence | `plugins/downlink/backend/src/export.rs:207` and `plugins/uplink/backend/src/services/export.rs:299` both define `csv_cell`. Downlink guards a leading `\r`, Uplink does not. Nothing ties the copies together. |
| Why it matters | The function guards against spreadsheet formula injection, so a fix in one copy and not the other leaves a hole, as the `\r` difference shows. |
| Suggestion | Add `\r` to Uplink's guard now. Move the function to a shared crate when either copy changes again. |
| Decision | Accept, fix now, 2026-11-05. |

### CMT-018

**A test-data stub names chunk 28, which is done**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Info |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `tools/testdata/src/downlink/mod.rs:34` says "They arrive with chunk 28's company list." Chunk 28 is done and the shipped list has over 1000 companies (`list.rs:97`). |
| Why it matters | It is error text a maintainer sees, and it no longer holds. |
| Suggestion | Update or drop the line. |
| Decision | Accept, 2026-11-05. |

### CMT-017

**Store helpers and the downlink Overview lack their comment**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-CMT |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `store.rs:32` `rights_text`, `:71` `stored` and `:77` `details_for` have no comment. `Overview.tsx:32-33` has a `//` comment about the frames directly above `useOverviewData`'s JSDoc (`:34`), and `Overview` (`:64`) has none. |
| Why it matters | The names do not say the rights are stored in `RightId::ALL` order, that `stored` gives the no-longer-here error, or that `details_for` falls back to empty details. |
| Suggestion | Add one line to each store helper, and move the frames comment to `Overview`. |
| Decision | Accept, 2026-11-05. |

### MOD-072

**follow.rs repeats the event insert and the name fallback**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `follow.rs:444-459` `insert_event` has its own `INSERT INTO request_event`; `mod.rs:316-328` has another with `letter`. `follow.rs:299-303` (`fill`) and `view.rs:404-408` (`id_reply`) each write the `"[your name]"` fallback. |
| Why it matters | A new event column or a change to the placeholder has to be made twice. |
| Suggestion | One `insert_event` that takes the letter, and one `name_or_blank(details)` beside `letter.rs`'s blanks. |
| Decision | Accept, 2026-11-05. |

### TEST-007

**Where a sent request opens, and the path's statuses, have no test**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-TEST |
| Note | MOD-new-2 in the text is MOD-069. Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `openingFollow` (`:28-34`), `closedWait` (`:37-42`) and `stageStatus` (`:44-65`) in `RequestPanel.tsx` decide which follow-up opens (DR-12, DR-13) and what each stage says. No test imports them; tests import only `.ts` modules. |
| Why it matters | This is UI logic with no test, where MOD-new-2's three versions of the rule meet. |
| Suggestion | Move them to `follow/followLines.ts` or `requests/path.ts` and test them. |
| Decision | Accept, 2026-11-05. |

### MOD-070

**view::request and mark are over the function limit**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-FUNC |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `view.rs:343-482` `request` is 139 lines: load, template, letter and blanks (re-deriving blanks that `letter_ready` and `compose` also decide), ID reply, follow-up source, assembly. `mod.rs:226-339` `mark` is 113 lines with a 65-line guard-and-value match (`:250-315`). |
| Why it matters | Changing how blanks are counted or what a mark accepts means reading the whole function, and the blanks rule is in three places. |
| Suggestion | Split `request` into `letter_of(...)` and `id_reply_of(...)`. Move `mark`'s match into `mark_value(view, mark)`. |
| Decision | Accept, 2026-11-05. |

### ERR-013

**The close dialog's default check has no error path, and its label repeats the six months**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-ERR |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `CloseDialog.tsx:36-39` calls `commands.downlinkDefaultCheck(today()).then(...)` with no `catch`. Until it returns, or if it fails, `suggested` is null, "In 6 months" is selected (`:28`), `checkOn` is null (`:42`), and the request closes with no check. The label (`:90`) is fixed text while `CHECK_AFTER_MONTHS` is in `follow.rs:21`. `ClosedStep.tsx:35` has the same `.then` with no error path. |
| Why it matters | The user can choose a check, see it selected, and get none, with nothing said. |
| Suggestion | Show `ErrorLine` on failure, keep Close disabled until `suggested` is known, and build the label from a months value the backend returns. |
| Decision | Accept, 2026-11-05. |

### ERR-012

**Close and Check again write in several steps, not one**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-STATE |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `follow.rs:487-495` `close` inserts the Closed event, then sets `check_on`, each in its own `ctx.with_db`. `follow.rs:540-545` `check_again` runs `start_request`, `set_rights`, then clears the check, in three. `with_db` (`crates/plugin-api/src/context.rs:78-84`) only locks the mutex and runs the closure, with no transaction. |
| Why it matters | If a later write fails, the request is closed with no check, or an empty request is left on the list and the old check stays. |
| Suggestion | Do each operation in one `with_db` closure, in one transaction. |
| Decision | Accept, 2026-11-05. |

### MOD-069

**The list and overview work out the reminder and complaint rules again, and disagree with Rust**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `followLines.ts:17-23` (`followNext`) rebuilds `follow_view` (`follow.rs:155-163`) with its own 14 days (`:11`). `RequestRow` (`view.rs:63-87`) lacks `can_remind`, `can_complain`, `complain_from`. A request reminded 14+ days ago then answered in full: the overview says "Complain to the regulator." while Rust's `can_complain` is false. `RequestPanel.tsx:28-34` `openingFollow` is a third version. |
| Why it matters | The overview tells the user to complain where the request offers nothing, and a rule change has to be made in two languages, as MOD-060. |
| Suggestion | Put `can_remind`, `can_complain`, `complain_from` on `RequestRow` and have `followNext` read them. |
| Decision | Accept, 2026-11-05. |

### MOD-060

**The UI works out a request's status rules again, and picks the last answer in a different order from Rust**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | High |
| Rule | CS-MOD |
| Note | Fixed in the chunk 30 commit, 2026-11-05. 2026-11-05 at 4d59535: mostly fixed. RequestView carries owes_answer and last_answer (view.rs:130-133, :242-259). Left: eventLine (progressLines.ts:62-65) still decides full or part itself and disagrees with Rust, see UI-009. Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `DueBox.tsx:59` repeats `owes_answer` (`progress.rs:203-208`). `WhatCame.tsx:8-10`, `progressLines.ts:123-124`, and `WaitStep.tsx:53` take the last answer by entry order; Rust `status()` uses `ordered()`, date order. `eventLine` decides full or part again. |
| Why it matters | An older-dated answer entered after a newer one would make the status and the missing box disagree. |
| Suggestion | Have `RequestView` carry `owesAnswer`, the last answer's ticks, and `missing`, worked out in Rust from `ordered()`. |
| Decision | Accept, fix now, 2026-11-05. |

### UI-009

**An answer marked on a request kept by hand always reads "Answered in part"**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Medium |
| Confidence | High |
| Rule | CS-STATUS |
| Note | Fixed in f8bf0e1. |
| Found | 2026-11-05 |
| Evidence | `view.rs:229-231` counts a full answer's items as `law.map(...).unwrap_or(1)`, so a request kept by hand has 1. `mod.rs:292-298` keeps ticks below `view.answer_items.len()`, 0 with no law, so it stores `""`. `progress.rs:216` compares 0 >= 1, so the status is AnsweredInPart. The Wait step still offers Answered (`dueLines.ts:66-67`). `progressLines.ts:63-65` compares 0 >= 0 and shows "Answered in full"; `:115-117` shows "Next: ask for the 0 missing things, or complain"; `rows.ts:59` puts the row in Follow up. No test marks an answer on a request kept by hand. |
| Why it matters | Every request kept by hand that gets an answer shows the wrong status in the list, the panel and the overview, and the UI and Rust use two rules for full. |
| Suggestion | Use 0 items for a request with no law in `progress_of`, or a plain full/part choice. Have the timeline take full or part from Rust. Add a test. |
| Decision | Accept, 2026-11-05. |

### MOD-065

**requests/ has 18 code files, and the Wait pieces form a group**

| Field | Value |
| --- | --- |
| Status | fixed |
| Severity | Low |
| Confidence | Medium |
| Rule | CS-FOLDER |
| Note | 2026-11-05 at 4d59535: the move is done. requests/ has send/, wait/ and follow/, and 8 code files of its own. |
| Found | 2026-11-05 |
| Evidence | structure.txt: `plugins/downlink/ui/src/pages/requests: 18 code files`. Seven belong to Wait and five to Send; chunk 31 adds Follow up. |
| Why it matters | The folder is past the line and still growing. |
| Suggestion | Move them to `requests/wait/` and `requests/send/` in their own commit. |
| Decision | Defer to chunk 31: move into wait/ and send/ in its own commit, 2026-11-05. |

