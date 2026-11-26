# Closed review findings

The full record of each closed finding, newest first. Statuses verified, rejected, accepted-risk, superseded. Only the `code-review-ledger` skill writes this file.

Nothing reads this file in full. The Summary has one row per closed finding, newest first, with the same columns as [review-findings.md](findings.md). Search it for a path or a few title words, then read that ID's details.

## Summary

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [MOD-327](closed/2026-W48.md#mod-327) | Low | verified | Suggested first and its lightbulb are written by hand in two pages, already differently | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:366, plugins/downlink/ui/src/pages/requests/AskStep.tsx:84 |
| [CMT-085](closed/2026-W48.md#cmt-085) | Low | verified | Two doc lines stack above loyalty_own, and the first is stale | plugins/uplink/tools/testdata/src/updates/mod.rs:193 |
| [MOD-328](closed/2026-W48.md#mod-328) | Info | verified | Checklist builds a Suggested first label string only the reorder head uses | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:362 |
| [MOD-326](closed/2026-W48.md#mod-326) | Low | verified | Three stylesheets write one selector twice, and one of the two values never applies | plugins/downlink/ui/src/pages/requests/Requests.module.css:111 |
| [CMT-084](closed/2026-W48.md#cmt-084) | Low | verified | AskStep's doc comment sits above FreshChoices, and AskStep has none | plugins/downlink/ui/src/pages/requests/AskStep.tsx:10 |
| [NAME-029](closed/2026-W48.md#name-029) | Low | verified | AppearanceGroup's local Segmented has the ui-kit piece's name and only renames its props | apps/desktop/src/routes/settings/AppearanceGroup.tsx:136 |
| [PERF-082](closed/2026-W48.md#perf-082) | Low | verified | Prepare's company lists draw every company, and a hand-over can bring up to 600 | plugins/downlink/ui/src/pages/prepare/CompanyLists.tsx:239 |
| [MOD-317](closed/2026-W48.md#mod-317) | Low | verified | The checklist's panel ref is written and never read | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:41 |
| [MOD-318](closed/2026-W48.md#mod-318) | Low | verified | The Settings groups' Props type is declared twice | apps/desktop/src/routes/settings/LaunchGroup.tsx:12 |
| [CMT-082](closed/2026-W48.md#cmt-082) | Low | verified | Two docs and a comment still describe the plain Table | docs/design/design-system.md:168 |
| [NAME-026](closed/2026-W48.md#name-026) | Low | verified | RunPanel's local Rows has the ui-kit Rows' name | plugins/uplink/ui/src/pages/accounts/guides/RunPanel.tsx:28 |
| [TEST-062](closed/2026-W48.md#test-062) | Low | verified | The paused-state table works out each row's launch choice from its name | tools/testdata/src/app/states.rs:311 |
| [TEST-061](closed/2026-W48.md#test-061) | Low | verified | Launch's fallback when Resume cannot resume jobs has no test | apps/desktop/src/router.tsx:46 |
| [TEST-060](closed/2026-W48.md#test-060) | Low | verified | One tellPeople test repeats the UI-031 test, and two still cast to Tell | plugins/uplink/ui/src/pages/accounts/tell/tellParts.test.ts:55 |
| [UI-035](closed/2026-W48.md#ui-035) | Low | verified | Scan's found list is still drawn inside a second box | plugins/uplink/ui/src/pages/accounts/ScanTab.module.css:43 |
| [MOD-321](closed/2026-W48.md#mod-321) | Low | verified | ListGroup and WindowedRows each draw the same strip-and-rows frame | packages/ui-kit/src/content/ListGroup/ListGroup.tsx:76 |
| [NAME-028](closed/2026-W48.md#name-028) | Low | verified | RowGroup names two types: the ui-kit's and the checklist's | plugins/uplink/ui/src/pages/accounts/checklist/checklistRows.ts:7 |
| [CMT-083](closed/2026-W48.md#cmt-083) | Low | verified | An old comment above .consequence still describes its grey box | apps/desktop/src/routes/catalog/Catalog.module.css:211 |
| [PERF-071](closed/2026-W48.md#perf-071) | Low | verified | A tick in the hand-over dialog redraws every item | apps/desktop/src/shell/HandoverDialog.tsx:61 |
| [UI-022](closed/2026-W48.md#ui-022) | Low | verified | Prepare's chosen-files list draws its own framed table and ! badge | plugins/uplink/ui/src/pages/prepare/ChosenFiles.module.css:2 |
| [UI-036](closed/2026-W48.md#ui-036) | Low | verified | Two pages reach inside Table to change its layout and naming cell | plugins/uplink/ui/src/pages/prepare/ChosenFiles.module.css:3 |
| [NAME-027](closed/2026-W48.md#name-027) | Low | verified | Two Uplink files name a private component Row, the ui-kit piece's name | plugins/uplink/ui/src/pages/move/ChoiceTable.tsx:46 |
| [MOD-320](closed/2026-W48.md#mod-320) | Low | verified | Choices finds a row by name to get back the row it just mapped | plugins/uplink/ui/src/pages/move/MoveItemStep.tsx:239 |
| [MOD-319](closed/2026-W48.md#mod-319) | Low | verified | The toggle of a shut group is written twice, in Find new and Review | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:71 |
| [PERF-075](closed/2026-W48.md#perf-075) | High | verified | Find new and Check existing build every service row, up to 600 | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:84 |
| [PERF-079](closed/2026-W48.md#perf-079) | High | verified | A page split into groups of 200 rows or fewer builds every row | packages/ui-kit/src/hooks/useRowWindow.ts:112 |
| [PERF-077](closed/2026-W48.md#perf-077) | Low | verified | Tell's windowed Results table can shift its columns as rows scroll in | plugins/uplink/ui/src/pages/accounts/tell/TellResults.tsx:113 |
| [MOD-309](closed/2026-W48.md#mod-309) | Low | verified | The selected checklist row is scrolled into view twice | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:44 |
| [MOD-310](closed/2026-W48.md#mod-310) | Low | verified | Who a Tell send goes to is worked out by tellPeople and tellResults | plugins/uplink/ui/src/pages/accounts/tell/tellParts.ts:45 |
| [MOD-312](closed/2026-W48.md#mod-312) | Low | verified | ListGroup's corner rules are written twice | packages/ui-kit/src/content/ListGroup/ListGroup.module.css:58 |
| [MOD-313](closed/2026-W48.md#mod-313) | Low | verified | useRowWindow, shared by two pieces, lives inside WindowedRows | packages/ui-kit/src/layout/WindowedRows/WindowedRows.tsx:67 |
| [TEST-058](closed/2026-W48.md#test-058) | Low | verified | WindowedRows' choice of scroll box has no test | packages/ui-kit/src/layout/WindowedRows/WindowedRows.tsx:22 |
| [NAME-025](closed/2026-W48.md#name-025) | Low | verified | reveal names three things around the checklist | plugins/uplink/ui/src/pages/accounts/checklist/useChecklistView.ts:75 |
| [UI-034](closed/2026-W48.md#ui-034) | Low | verified | Two gallery samples set a height inline, and WindowedRows takes style for them | apps/desktop/src/gallery/samples/content.tsx:134 |
| [TEST-059](closed/2026-W48.md#test-059) | Low | verified | tellPeople's test sits in tellStatus.test.ts and casts a partial object to Tell | plugins/uplink/ui/src/pages/accounts/tell/tellStatus.test.ts:49 |
| [PERF-076](closed/2026-W48.md#perf-076) | Low | verified | Saving the Tell message sends the whole contact state twice | apps/desktop/src-tauri/src/commands/uplink/tell.rs:60 |
| [PERF-067](closed/2026-W48.md#perf-067) | Low | verified | Scan's found list redraws every service for each progress report | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:131 |
| [PERF-074](closed/2026-W48.md#perf-074) | High | verified | Scan's found list builds every service, up to 600 | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:132 |
| [CMT-081](closed/2026-W48.md#cmt-081) | Low | verified | The capped-box comment in Gallery.module.css sits above the wrong rule | apps/desktop/src/gallery/Gallery.module.css:45 |
| [MOD-314](closed/2026-W48.md#mod-314) | Low | verified | The journey place to route step is written twice | apps/desktop/src/router.tsx:49 |
| [PERF-078](closed/2026-W48.md#perf-078) | Low | accepted-cost | The Tell message commands still build the whole Tell in the backend, then keep three fields | apps/desktop/src-tauri/src/commands/uplink/tell.rs:69 |
| [MOD-302](closed/2026-W48.md#mod-302) | Medium | verified | A style change puts every screen on the deep list through the generated stylesheets | tools/design/screen-scope.mjs:28 |
| [ERR-087](closed/2026-W48.md#err-087) | Low | verified | design:snapshots --show can pair a change with an older run's picture | tools/design/snapshots.mjs:173 |
| [TEST-057](closed/2026-W48.md#test-057) | Low | verified | The gallery's fit-the-window limit is not in pnpm check | tools/design/kit-pieces.mjs:167 |
| [MOD-303](closed/2026-W48.md#mod-303) | Low | verified | The stale-frame check walks the frames folder itself | tools/design/frame-markup.mjs:133 |
| [CMT-080](closed/2026-W48.md#cmt-080) | Low | verified | project-structure's ui-kit and design-tool lists lack pieces and tools | docs/app/project-structure.md:148 |
| [DEP-026](closed/2026-W48.md#dep-026) | Low | verified | cookie 0.18.2 has a nonce-reuse advisory, fixed in 0.18.3 | RUSTSEC-2026-0594 |
| [MOD-304](closed/2026-W48.md#mod-304) | Low | verified | Native checkbox styles are left on three pages that use the ui-kit's Checkbox | plugins/uplink/ui/src/pages/move/MoveSteps.module.css:88 |
| [MOD-301](closed/2026-W48.md#mod-301) | Info | verified | The inside focus ring is the same calc in five styles | packages/ui-kit/src/content/ListGroup/ListGroup.module.css:49 |
| [UI-031](closed/2026-W48.md#ui-031) | Medium | verified | Retry confirms only the failed count and emails everyone still to tell | plugins/uplink/ui/src/pages/accounts/tell/TellResults.tsx:135 |
| [ERR-084](closed/2026-W48.md#err-084) | Medium | verified | Tell more people is undone by the next read while anyone has failed | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:72 |
| [ERR-085](closed/2026-W48.md#err-085) | Medium | verified | A failed Send shows no error | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:120 |
| [ERR-086](closed/2026-W48.md#err-086) | Medium | verified | A page's read error and action error share one slot | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:251 |
| [UI-032](closed/2026-W48.md#ui-032) | Medium | verified | Accounts shows an unknown scan state as Nothing to scan yet | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:36 |
| [MOD-305](closed/2026-W48.md#mod-305) | Low | verified | Move and useTell are over 100 lines | plugins/uplink/ui/src/pages/move/Move.tsx:31 |
| [PERF-065](closed/2026-W48.md#perf-065) | Low | verified | Typing the message or subject walks every contact | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:58 |
| [PERF-066](closed/2026-W48.md#perf-066) | Low | verified | One contact pick reads and sends the whole Tell state twice | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:32 |
| [PERF-069](closed/2026-W48.md#perf-069) | Low | verified | The checklist sets up its scroll fade again on every render | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.tsx:157 |
| [ERR-088](closed/2026-W48.md#err-088) | Low | verified | A read that started before a tick's write can undo the tick for up to half a second | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:83 |
| [MOD-308](closed/2026-W48.md#mod-308) | Low | verified | Tell's Pick all is decided twice, by withPicks and by pick_all | plugins/uplink/ui/src/pages/accounts/tell/tellParts.ts:30 |
| [PERF-063](closed/2026-W48.md#perf-063) | High | verified | One tick redraws every row of Tell's contacts and Find new | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:473 |
| [PERF-064](closed/2026-W48.md#perf-064) | High | verified | Searching contacts remounts the rows, whose keys hold the filtered position | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:217 |
| [ERR-089](closed/2026-W48.md#err-089) | Low | verified | A failed tick's undo is wired by a ref set during render | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:89 |
| [PERF-073](closed/2026-W48.md#perf-073) | Low | verified | WindowedRows measures the page after every render | packages/ui-kit/src/layout/WindowedRows/WindowedRows.tsx:49 |
| [DEP-003](closed/2026-W48.md#dep-003) | High | superseded | block-buffer 0.10.4 can corrupt its cursor after a caught panic, with no fix on Tauri 2 | `GHSA-qwgh-2vcv-g2f7` |
| [DEP-018](closed/2026-W48.md#dep-018) | Low | superseded | picomatch 4.0.7 has a regex denial-of-service advisory, build-time only | pnpm-lock.yaml:780 |
| [SEC-111](closed/2026-W48.md#sec-111) | Low | accepted-risk | npx wf can fetch an unrelated npm package where the kit is not installed | .workflow/config.json:364 |
| [UI-026](closed/2026-W48.md#ui-026) | Low | verified | Table's framed form and Reply set Table's own look tokens, so a look's values never reach them | packages/ui-kit/src/content/Table/Table.module.css:46 |
| [UI-027](closed/2026-W48.md#ui-027) | Low | verified | GuideTabs' task-name field is a bare input, not the ui-kit's TextField | packages/ui-kit/src/content/GuideTabs/GuideTabs.tsx:65 |
| [MOD-296](closed/2026-W48.md#mod-296) | Low | verified | The frame check's falling-count machinery is spent: every count is zero | tools/design/frame-check.mjs:98 |
| [CMT-079](closed/2026-W48.md#cmt-079) | Low | verified | theme-audit still says frame.css's sizes wait for chunk 39a | tools/design/theme-audit.mjs:19 |
| [CMT-077](closed/2026-W48.md#cmt-077) | Low | verified | GuideTabs says its class only places the text Buttons, but it changes their padding and gap | packages/ui-kit/src/content/GuideTabs/GuideTabs.module.css:52 |
| [CMT-078](closed/2026-W48.md#cmt-078) | Low | verified | InfoRow's comment calls it a label and value | packages/ui-kit/src/content/InfoList/InfoList.tsx:26 |
| [MOD-294](closed/2026-W48.md#mod-294) | Medium | verified | The ! refused mark is drawn in six page stylesheets, and the ui-kit has no piece for it | plugins/uplink/ui/src/pages/prepare/ChosenFiles.module.css:74 |
| [UI-028](closed/2026-W48.md#ui-028) | Medium | verified | Scan shows Nothing to scan yet as a Placeholder above a list that has rows | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:45 |
| [UI-029](closed/2026-W48.md#ui-029) | Medium | verified | A failed company search keeps its loading bar moving beside the error | plugins/downlink/ui/src/pages/prepare/CompanyLists.tsx:78 |
| [MOD-298](closed/2026-W48.md#mod-298) | Low | verified | The failed load with Try again is hand-written on six screens | plugins/uplink/ui/src/pages/move/Move.tsx:73 |
| [ARCH-013](closed/2026-W48.md#arch-013) | Info | verified | NoPlugin is shared from inside a route's file | apps/desktop/src/routes/plugin/PluginPart.tsx:6 |
| [MOD-299](closed/2026-W48.md#mod-299) | Low | verified | The still page's motion rules are written twice | apps/desktop/src/gallery/GalleryScreen.tsx:13 |
| [TEST-056](closed/2026-W48.md#test-056) | Low | verified | The spec reminder's generated-file branch is untested for the gallery | tools/design/spec-reminder.mjs:32 |
| [MOD-300](closed/2026-W48.md#mod-300) | Info | rejected | The gallery's types.ts also holds two helpers | apps/desktop/src/gallery/types.ts:39 |
| [MOD-297](closed/2026-W48.md#mod-297) | Low | rejected | The column that lets a Placeholder fill its pane is written five times | packages/ui-kit/src/feedback/Placeholder/Placeholder.module.css:4 |
| [UI-030](closed/2026-W47.md#ui-030) | Low | rejected | Tell's No contacts match stays a paragraph | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:219 |
| [MOD-282](closed/2026-W47.md#mod-282) | Low | verified | One address tip still uses the system's title beside the Tooltip piece | plugins/uplink/ui/src/pages/accounts/guide/GuideEditor.tsx:182 |
| [MOD-281](closed/2026-W47.md#mod-281) | Low | verified | The same transition and rise-in blocks are copied across ui-kit pieces | packages/ui-kit/src/controls/Button/Button.module.css |
| [DEP-025](closed/2026-W47.md#dep-025) | Low | verified | url 2.5.8: Url::origin() overflows the stack on nested blob: URLs | RUSTSEC-2026-0592 |
| [MOD-291](closed/2026-W47.md#mod-291) | Low | verified | design:frames --update can raise a count, so the falling-only rule has a way round | tools/design/frame-check.mjs:93 |
| [MOD-292](closed/2026-W47.md#mod-292) | Low | verified | The breakpoint check reads only the min-width: and max-width: forms | tools/design/theme-audit.mjs |
| [CMT-076](closed/2026-W47.md#cmt-076) | Low | verified | Three comments that no longer hold | crates/core/src/app/mod.rs:1 |
| [MOD-283](closed/2026-W47.md#mod-283) | Low | verified | Whether a chosen file is missing is decided twice | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:326 |
| [NAME-022](closed/2026-W47.md#name-022) | Low | verified | Place means two things in gmail_imap | plugins/uplink/backend/src/gmail_imap/pass.rs:32 |
| [PERF-038](closed/2026-W47.md#perf-038) | High | verified | A resumed Gmail read, scan, or copy fetches everything before its place again | plugins/uplink/backend/src/gmail_imap/pass.rs:70 |
| [PERF-044](closed/2026-W47.md#perf-044) | Medium | verified | Pausing a Guides run waits for every web task already running | plugins/uplink/backend/src/services/guides/run.rs:288 |
| [SEC-106](closed/2026-W47.md#sec-106) | Low | verified | A grouped Gmail body fetch holds up to 50 unchecked bodies before the size check | plugins/uplink/backend/src/gmail_imap/pass.rs fetch_bodies |
| [SEC-107](closed/2026-W47.md#sec-107) | Low | verified | A Claude reply whose usage cannot be read counts as free | crates/core/src/ai/claude/task.rs:292 |
| [SEC-108](closed/2026-W47.md#sec-108) | Low | verified | A body the server does not return is copied as an empty message and counted as copied | plugins/uplink/backend/src/gmail_imap/pass.rs:167 |
| [SEC-109](closed/2026-W47.md#sec-109) | Low | verified | The Guides confirmation and the manifest leave out that each service's category is sent | plugins/uplink/backend/src/services/guides/request.rs:34 |
| [ERR-081](closed/2026-W47.md#err-081) | Low | verified | The Guides search and category carry over between Find new and Check existing | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:95 |
| [MOD-250](closed/2026-W47.md#mod-250) | Low | verified | The N fewer or more count sentence is written twice | plugins/uplink/ui/src/pages/move/MoveCheck.tsx:179 |
| [MOD-251](closed/2026-W47.md#mod-251) | Low | verified | Move pages group numbers with the machine's locale, not the ui-kit's grouped | plugins/uplink/ui/src/pages/move/moveNotes.ts:23 |
| [MOD-252](closed/2026-W47.md#mod-252) | Info | verified | SelectableRow's flat style is declared in two places | packages/ui-kit/src/content/SelectableRow/SelectableRow.module.css:65 |
| [TEST-050](closed/2026-W47.md#test-050) | Low | verified | Downlink's today() is tested in companyLines.test.ts | plugins/downlink/ui/src/text/companyLines.test.ts:36 |
| [UI-020](closed/2026-W47.md#ui-020) | Low | verified | The finished scan still says the checklist fills in as the scan goes | plugins/uplink/ui/src/pages/accounts/ScanTab.tsx:110 |
| [UI-021](closed/2026-W47.md#ui-021) | Low | verified | The new-permission box says one more thing while it lists every new line | apps/desktop/src/routes/catalog/PluginDetail.tsx:251 |
| [CMT-065](closed/2026-W47.md#cmt-065) | Low | verified | Accounts' comment says three tabs | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:215 |
| [CMT-066](closed/2026-W47.md#cmt-066) | Low | verified | A stray comment and a garbled reference in Uplink's format.ts | plugins/uplink/ui/src/text/format.ts:137 |
| [CMT-067](closed/2026-W47.md#cmt-067) | Low | verified | ProposalAsk's doc names a field that does not exist | crates/plugin-api/src/assistant.rs:50 |
| [CMT-068](closed/2026-W47.md#cmt-068) | Low | verified | The checklist bar's comment says the active filter is bold, but Done never is | plugins/uplink/ui/src/pages/accounts/checklist/ChecklistControls.tsx:19 |
| [CMT-069](closed/2026-W47.md#cmt-069) | Info | verified | switchOptions has no comment | plugins/uplink/ui/src/pages/accounts/guide/foundView.ts:17 |
| [PERF-011](closed/2026-W47.md#perf-011) | Low | verified | The 600-row checklist re-renders whole on every poll and tick | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:92 |
| [MOD-247](closed/2026-W47.md#mod-247) | Info | verified | Counts are pluralised by hand across pages while the ui-kit has counted | packages/ui-kit/src/text/format.ts:7 |
| [SEC-110](closed/2026-W47.md#sec-110) | Low | verified | A restored backup picks the SMTP server Tell's confirmation offers, and a Send gives it the new mailbox password | crates/core/src/data_folder/backup.rs:349 |
| [PERF-055](closed/2026-W47.md#perf-055) | High | verified | A paused Gmail read rewrites every message read so far, and a resume reads them all back before its first progress | plugins/uplink/backend/src/gmail_imap/mod.rs:317 |
| [ERR-083](closed/2026-W47.md#err-083) | Medium | verified | Signing in to Gmail again resumes the old paused read, and a paused read cuts the labels the scan and copy read | plugins/uplink/backend/src/gmail_imap/mod.rs:135 |
| [PERF-056](closed/2026-W47.md#perf-056) | Low | verified | A stopped Claude round keeps running for up to 300 s outside the three-at-once limit | crates/core/src/ai/claude/task.rs:233 |
| [PERF-058](closed/2026-W47.md#perf-058) | Low | verified | A resumed Gmail read counts the rest of a folder by fetching every later UID | plugins/uplink/backend/src/imap.rs:462 |
| [PERF-059](closed/2026-W47.md#perf-059) | Low | verified | Guides rebuilds every pick row each render, so FindNew's memos miss and rows with added tasks always redraw | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:118 |
| [TEST-053](closed/2026-W47.md#test-053) | Low | verified | The Gmail read's resume fallbacks have no test, and a changed UIDVALIDITY counts the folder twice | plugins/uplink/backend/src/gmail_imap/mod.rs:351 |
| [TEST-054](closed/2026-W47.md#test-054) | Low | verified | No Uplink test shows a pause stops a Guides run's running web tasks | plugins/uplink/backend/src/services/guides/run.rs:238 |
| [MOD-268](closed/2026-W47.md#mod-268) | Low | verified | send_rounds writes count-the-rest-of-the-share three times | crates/core/src/ai/claude/task.rs:320 |
| [MOD-269](closed/2026-W47.md#mod-269) | Low | verified | PluginContext::web_task is used only by core's tests | crates/plugin-api/src/context.rs:192 |
| [MOD-270](closed/2026-W47.md#mod-270) | Low | verified | The watch's newer-Takeout day uses SQLite's clock, not the app's today | plugins/uplink/backend/src/finish/store.rs:95 |
| [MOD-272](closed/2026-W47.md#mod-272) | Low | verified | app::settings re-exports storage::settings, and the store calls itself through it | crates/core/src/app/mod.rs:5 |
| [MOD-273](closed/2026-W47.md#mod-273) | Low | verified | services/store.rs is 608 lines | plugins/uplink/backend/src/services/store.rs:1 |
| [CMT-072](closed/2026-W47.md#cmt-072) | Low | verified | Comments that no longer hold after 38s | plugins/uplink/backend/src/gmail_imap/store.rs:1 |
| [UI-023](closed/2026-W47.md#ui-023) | Low | verified | The empty checklist says it fills in as the scan goes, whatever the scan's state | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:180 |
| [DATA-001](closed/2026-W47.md#data-001) | Info | verified | The model leaves out gmail_imap_message.is_read's check | docs/plugins/uplink/data-model/gmail-imap.md:25 |
| [MOD-280](closed/2026-W47.md#mod-280) | Low | verified | A busy Button still submits a form | packages/ui-kit/src/controls/Button/Button.tsx |
| [CMT-074](closed/2026-W47.md#cmt-074) | Info | verified | Picked::source has no comment | plugins/uplink/backend/src/services/ship/pick.rs:60 |
| [UI-024](closed/2026-W47.md#ui-024) | Medium | verified | DateField remounts its input when the refusal tip appears, so focus is lost | packages/ui-kit/src/content/Tooltip/Tooltip.tsx:22 |
| [PERF-061](closed/2026-W47.md#perf-061) | Low | verified | The busy progress bar animates left forever | packages/ui-kit/src/feedback/Progress/Progress.module.css |
| [CMT-075](closed/2026-W47.md#cmt-075) | Low | verified | missingArchiveLine's comment sits over archiveAsideLine | plugins/uplink/ui/src/text/format.ts:228 |
| [MOD-284](closed/2026-W47.md#mod-284) | Low | verified | GuideEditor is 144 lines, over the 100-line limit | plugins/uplink/ui/src/pages/accounts/guide/GuideEditor.tsx:197 |
| [MOD-285](closed/2026-W47.md#mod-285) | Low | verified | The write-or-check routine is written twice | tools/design/kit-css.mjs:91 |
| [MOD-286](closed/2026-W47.md#mod-286) | Low | verified | kit.css class names have no collision guard | tools/design/kit-css.mjs:33 |
| [TEST-055](closed/2026-W47.md#test-055) | Low | verified | The kit styles check's compare is untested | tools/design/kit-css.test.mjs |
| [PERF-060](closed/2026-W47.md#perf-060) | Medium | verified | The Shipping list parses the whole catalog once per candidate service | plugins/uplink/backend/src/services/ship/mod.rs |
| [MOD-275](closed/2026-W47.md#mod-275) | Low | verified | ShipMany retypes the services folder path | plugins/uplink/ui/src/pages/accounts/guide/ship/ShipMany.tsx |
| [MOD-276](closed/2026-W47.md#mod-276) | Low | verified | ShipView is about 120 lines, and Choose-repo and the status mapping are written twice | plugins/uplink/ui/src/pages/accounts/guide/ship/ShipView.tsx |
| [MOD-277](closed/2026-W47.md#mod-277) | Low | verified | ship_list, ship_panel_tasks, and the desktop commands repeat lookups | plugins/uplink/backend/src/services/ship/mod.rs |
| [CMT-073](closed/2026-W47.md#cmt-073) | Info | verified | uplink_ship_choose_repo has no doc comment | apps/desktop/src-tauri/src/commands/uplink/ship.rs |
| [MOD-278](closed/2026-W47.md#mod-278) | Low | verified | ship/tests.rs is 692 lines | plugins/uplink/backend/src/services/ship/tests.rs |
| [MOD-248](closed/2026-W47.md#mod-248) | Low | verified | GuidesTab is past 100 lines again and makes the same run check four times | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:83 |
| [PERF-051](closed/2026-W47.md#perf-051) | Low | verified | Downlink's hand-over and move prepare a statement per row | plugins/downlink/backend/src/companies/store.rs:99 |
| [PERF-053](closed/2026-W47.md#perf-053) | Low | verified | Company search calls the backend on each keystroke and reads every company's domains | plugins/downlink/ui/src/pages/prepare/CompanyLists.tsx:12 |
| [MOD-254](closed/2026-W47.md#mod-254) | Low | verified | Downlink's data model and schema disagree in places | docs/plugins/downlink/data-model.md:8 |
| [MOD-255](closed/2026-W47.md#mod-255) | Low | verified | Downlink's Sensitive data leaves out the correction text and references | docs/plugins/downlink/data-model.md:208 |
| [MOD-257](closed/2026-W47.md#mod-257) | Low | verified | The Requests store's edge leaks both ways | plugins/downlink/backend/src/requests/rows.rs:80 |
| [MOD-259](closed/2026-W47.md#mod-259) | Low | verified | Column checks in the new schemas have no names | plugins/downlink/backend/migrations/0001-schema.sql:9 |
| [MOD-260](closed/2026-W47.md#mod-260) | Low | verified | A received day after the sent day is held only by the app | plugins/downlink/backend/migrations/0001-schema.sql:84 |
| [NAME-021](closed/2026-W47.md#name-021) | Low | verified | right_id and law_id end in _id but refer to no table | plugins/downlink/backend/migrations/0001-schema.sql:103 |
| [CMT-070](closed/2026-W47.md#cmt-070) | Low | verified | Company comments no longer hold after the store move | plugins/downlink/backend/src/companies/mine.rs:58 |
| [TEST-051](closed/2026-W47.md#test-051) | Low | verified | The interrupted-removal test no longer makes a partial removal | plugins/downlink/backend/src/remove.rs:233 |
| [PERF-054](closed/2026-W47.md#perf-054) | Low | verified | SQLite connections open with no busy timeout | crates/core/src/storage/mod.rs:84 |
| [MOD-261](closed/2026-W47.md#mod-261) | Low | verified | PluginContext::open_file is used only by a core test | crates/plugin-api/src/context.rs:106 |
| [MOD-263](closed/2026-W47.md#mod-263) | Low | verified | The jobs, files and journeys stores depend on the code that calls them | crates/core/src/storage/jobs.rs:9 |
| [MOD-264](closed/2026-W47.md#mod-264) | Low | verified | The five stores return two error types, so callers wrap each result | crates/core/src/storage/files.rs:11 |
| [MOD-265](closed/2026-W47.md#mod-265) | Low | verified | The app's own owner being null is decided in four places | crates/core/src/storage/plugins.rs:159 |
| [TEST-052](closed/2026-W47.md#test-052) | Low | verified | The all-or-none commit of chosen files has no test | crates/core/src/plugin_host/chosen.rs:216 |
| [MOD-256](closed/2026-W47.md#mod-256) | Low | verified | takeout_file.state has five values in code, three in the model | plugins/uplink/backend/src/takeout/chosen.rs:231 |
| [MOD-258](closed/2026-W47.md#mod-258) | Low | verified | Takeout filter and contact keys are MAX(n) + 1 from a table name passed in | plugins/uplink/backend/src/takeout/read.rs:297 |
| [PERF-047](closed/2026-W47.md#perf-047) | Low | verified | The end of the Takeout read and 'I sent it' prepare a statement per row | plugins/uplink/backend/src/takeout/mod.rs:300 |
| [MOD-267](closed/2026-W47.md#mod-267) | Low | verified | guide_store/store.rs is 639 lines and holds the runs and the guide rows | plugins/uplink/backend/src/services/guide_store/store.rs:405 |
| [PERF-048](closed/2026-W47.md#perf-048) | Low | accepted-cost | Prepare status lists the chosen files' folders and stats each file on every refetch | plugins/uplink/backend/src/takeout/chosen.rs:330 |
| [CMT-071](closed/2026-W47.md#cmt-071) | Low | verified | get_flag and set_flag have no comment | crates/core/src/app/settings.rs:103 |
| [PERF-052](closed/2026-W47.md#perf-052) | Low | verified | Saving an own company and adding chosen files commit each write alone | plugins/downlink/backend/src/companies/mine.rs:183 |
| [STD-018](closed/2026-W47.md#std-018) | Info | verified | The sql schema check skips queries built from a store's constant | tools/check/sql-schema.mjs:109 |
| [PERF-050](closed/2026-W47.md#perf-050) | Low | verified | keychain_entry and job have no index usable on plain plugin_id | crates/core/migrations/0001-schema.sql:95 |
| [PERF-049](closed/2026-W47.md#perf-049) | Low | verified | Reading the Prepare status takes the plugin database's write lock | apps/desktop/src-tauri/src/commands/uplink/prepare.rs:50 |
| [SEC-007](closed/2026-W47.md#sec-007) | Low | accepted-risk | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |
| [MOD-253](closed/2026-W47.md#mod-253) | Low | verified | read_listed is past 100 lines and holds four jobs | plugins/uplink/backend/src/takeout/archive.rs:172 |
| [PERF-043](closed/2026-W47.md#perf-043) | Low | verified | The scan clones each message's date before filtering it | plugins/uplink/backend/src/services/scan/organizations/mod.rs:85 |
| [PERF-042](closed/2026-W47.md#perf-042) | Low | verified | The Guides view looks up and clones each row's shipped guide per task, and a tick builds the lists twice | plugins/uplink/backend/src/services/guides/list.rs:117 |
| [PERF-041](closed/2026-W47.md#perf-041) | Low | verified | Per-row statements on the IMAP paths are not prepared once | plugins/uplink/backend/src/gmail_imap/mod.rs:438 |
| [PERF-040](closed/2026-W47.md#perf-040) | Medium | verified | A copy pass reads every Message-ID of every destination folder with no paging or pause | plugins/uplink/backend/src/moving/copy/run.rs:291 |
| [PERF-039](closed/2026-W47.md#perf-039) | High | verified | The Gmail copy fetches each message body in its own round trip | plugins/uplink/backend/src/gmail_imap/pass.rs:127 |
| [SEC-105](closed/2026-W47.md#sec-105) | Low | verified | A web task with no share set runs with no cap in core | crates/plugin-api/src/web_task.rs:25 |
| [SEC-104](closed/2026-W47.md#sec-104) | Low | verified | A task with no reply is counted without the pages it may have read | crates/core/src/ai/claude/task.rs:282 |
| [ERR-080](closed/2026-W47.md#err-080) | Low | verified | The download slot is given back by hand in three places beside the guard written for it | crates/core/src/ai/local/models.rs:240 |
| [CMT-063](closed/2026-W47.md#cmt-063) | Low | verified | The model data limit's comment says per request, but a proposal sends several blocks each cut on its own | crates/core/src/ai/marked.rs:5 |
| [TEST-049](closed/2026-W47.md#test-049) | Low | verified | Uplink's lib.rs holds the tests for provider choice, the Takeout read, Tell, and a migration | plugins/uplink/backend/src/lib.rs:333 |
| [MOD-244](closed/2026-W47.md#mod-244) | Info | verified | The registrable-domain rule lives in guide_proposal.rs and is used by the scan | plugins/uplink/backend/src/services/guide_proposal.rs:293 |
| [MOD-245](closed/2026-W47.md#mod-245) | Low | verified | Companies regrew to 126 lines and writes its list refetch twice | plugins/downlink/ui/src/pages/prepare/Companies.tsx:19 |
| [MOD-246](closed/2026-W47.md#mod-246) | Low | verified | guides::run::send_all is over 100 lines again | plugins/uplink/backend/src/services/guides/run.rs:213 |
| [NAME-019](closed/2026-W47.md#name-019) | Low | verified | Task means both a guide's tab and a Claude web task in the same code | plugins/uplink/backend/src/services/guides/run.rs:29 |
| [UI-019](closed/2026-W47.md#ui-019) | Low | verified | The replace-with-found-guide dialog always says our guide brings yours back | plugins/uplink/ui/src/pages/accounts/guide/useReplaceFound.tsx:50 |
| [UI-018](closed/2026-W47.md#ui-018) | Low | verified | The assistant's question box draws its own framed field and shows no keyboard focus | apps/desktop/src/shell/assistant/AssistantPanel.tsx:333 |
| [ARCH-008](closed/2026-W47.md#arch-008) | Medium | verified | The shell and core carry the Gmail plugin's guide wording | `ProposalCard.tsx:29` |
| [MOD-232](closed/2026-W47.md#mod-232) | Low | verified | Select all builds the whole Move view in the command just to get folder names | apps/desktop/src-tauri/src/commands/uplink/moving.rs:48 |
| [MOD-203](closed/2026-W47.md#mod-203) | Low | verified | Find and Check repeat the same start, queue, and tick code | plugins/uplink/backend/src/services/guides/run.rs:36 |
| [CMT-064](closed/2026-W47.md#cmt-064) | Info | verified | saved_tool_servers has no comment | crates/core/src/ai/tool_server.rs:214 |
| [E2E-012](#e2e-012) | Low | verified | A paused request's history still says "Due 2 Apr" | dr-requests-id |
| [E2E-013](#e2e-013) | Low | verified | The Requests header says "Nothing needs you" while a check is due | Requests header |
| [E2E-019](#e2e-019) | Low | verified | A double full stop, and Write a reminder shown twice | dr-requests-letter, dr-requests-extended |
| [E2E-020](#e2e-020) | Low | verified | Copy the letter fails with a raw browser error, and the long letter's draft does not open | dr-requests-send |
| [E2E-021](#e2e-021) | Info | verified | The scenarios use the real shipped company list, not the spec's test list | downlink scenarios |
| [E2E-003](#e2e-003) | Medium | verified | Letter edits are lost when the user leaves the letter step any way but Next | dr-requests-letter |
| [E2E-022](#e2e-022) | Medium | verified | Old Gmail address is accepted as the new address | uplink-setup |
| [E2E-023](#e2e-023) | Medium | verified | A paused scan reads 0 of N while it shows the services it found | uplink-scan |
| [E2E-024](#e2e-024) | Medium | verified | Next disappears when the filter leaves one service | uplink-checklist |
| [E2E-025](#e2e-025) | Medium | verified | IMAP summary shows 0 contacts and 0 calendars as if counted | uplink-prepare-imap |
| [E2E-026](#e2e-026) | Medium | verified | The failed folder is not shown before reconnecting, and the retry offers every folder | uplink-move-copy |
| [E2E-027](#e2e-027) | Medium | verified | Retry the 4 asks to send, then says to connect on Move first | uplink-notify |
| [E2E-028](#e2e-028) | Low | verified | The Watch step promises a stop it does not offer | uplink-finish-watch |
| [E2E-029](#e2e-029) | Low | verified | The city-permits.gov.test row is named Gov | uplink-scan |
| [E2E-030](#e2e-030) | Low | verified | Checklist Export gives no sign that it saved, or where | uplink-checklist |
| [E2E-031](#e2e-031) | Low | verified | An archive with no mail shows counted zeros | uplink-prepare |
| [E2E-032](#e2e-032) | Low | verified | Bring in your mail does not say contacts and calendars are read | uplink-prepare |
| [E2E-033](#e2e-033) | Low | verified | Step tiles are cut off at 800 by 560 | uplink-move, uplink-prepare |
| [E2E-034](#e2e-034) | Low | verified | A typed copy count is taken only on Enter | uplink-move-check |
| [E2E-035](#e2e-035) | Low | verified | The missing-archive error sits far below the Choose button | uplink-prepare |
| [E2E-036](#e2e-036) | Low | verified | A 64-character domain label is refused as not a full address | uplink-setup |
| [E2E-037](#e2e-037) | Low | verified | A newer Takeout with nothing new says only Nothing to review | uplink-finish-watch |
| [E2E-038](#e2e-038) | Low | verified | The saved mail file is not marked out of date after the folders change | uplink-move-mail |
| [E2E-039](#e2e-039) | Low | verified | Saved mail file names the data folder, org.freeorbit.desktop | uplink-move-mail |
| [E2E-040](#e2e-040) | Low | verified | No-send mode says sent, gives no copy feedback, and loses the edited message | uplink-notify |
| [E2E-041](#e2e-041) | Low | verified | Calendar IMAP help reads Calendar are saved | uplink-move-calendar |
| [E2E-042](#e2e-042) | Low | verified | A row with its own sections has no Check for newer steps | uplink-assistant |
| [E2E-043](#e2e-043) | Low | verified | Replace dialog promises our guide on a row that has none | uplink-assistant |
| [E2E-044](#e2e-044) | Low | verified | Ollama address applies only on leaving the field, and Gemma is still suggested | settings-ai, uplink-assistant |
| [E2E-045](#e2e-045) | Info | verified | Scan rows show years, while GM-13 says earliest and latest date | uplink-scan |
| [E2E-047](#e2e-047) | Info | verified | Split Takeout parts are picked one file at a time | uplink-prepare |
| [E2E-048](#e2e-048) | Info | verified | There is no advanced mode setting, so the on and off runs cannot be done | settings |
| [E2E-049](#e2e-049) | Info | verified | DS-DR-19 and DS-DR-20 test data disagree with the scenarios and the shipped catalog | uplink test data |
| [E2E-051](#e2e-051) | Info | verified | A contact with two emails shows one address in Tell your contacts | uplink-notify |
| [E2E-050](#e2e-050) | Info | verified | No late proposal on a finished Proton journey | uplink-finish-watch |
| [TEST-010](closed/2026-W47.md#test-010) | Low | superseded | Freeorbit's frame checks moved into a kit extension with no test | tools/docs/freeorbit-docs.mjs:14 |
| [MOD-121](closed/2026-W47.md#mod-121) | Info | superseded | wf.mjs spells the Who decides start marker by hand | freeorbit-workflow bin/wf.mjs:81 |
| [CMT-025](closed/2026-W47.md#cmt-025) | Info | superseded | Three exported functions in the kit's ai.mjs have no doc comment | freeorbit-workflow lib/ai.mjs:39 |
| [ERR-024](closed/2026-W47.md#err-024) | Low | superseded | wf scan reports a scanner that never ran as one that found something, and always exits 0 | freeorbit-workflow lib/review.mjs:54 |
| [ERR-025](closed/2026-W47.md#err-025) | Info | superseded | wf scan diff --light with no commit wipes the scan folder, then fails in git | freeorbit-workflow bin/wf.mjs:112 |
| [TEST-011](closed/2026-W47.md#test-011) | Info | superseded | The kit's scan failure paths, full mode, and the wf scan arguments have no test | freeorbit-workflow test/review.test.mjs:23 |
| [MOD-122](closed/2026-W47.md#mod-122) | Info | superseded | structure-scan.py assumes Freeorbit's Rust and TypeScript layout and does not say so | freeorbit-workflow plugins/review/scripts/structure-scan.py:26 |
| [CMT-026](closed/2026-W47.md#cmt-026) | Info | superseded | ledger_test.py's usage line names its old path | freeorbit-workflow plugins/review/scripts/ledger_test.py:4 |
| [TEST-012](closed/2026-W47.md#test-012) | Low | superseded | The kit's docs check has no test for a synced doc that is missing | freeorbit-workflow lib/docsync.mjs:85 |
| [MOD-124](closed/2026-W47.md#mod-124) | Info | superseded | A bad docs.synced entry stops doc:check instead of being listed with the other problems | freeorbit-workflow lib/docsync.mjs:53 |
| [MOD-125](closed/2026-W47.md#mod-125) | Info | superseded | docProblems reads the project's copy two ways | freeorbit-workflow lib/docsync.mjs:57 |
| [MOD-126](closed/2026-W47.md#mod-126) | Info | superseded | A helper sits between two imports in the kit's check.mjs | freeorbit-workflow lib/docs/check.mjs:17 |
| [MOD-128](closed/2026-W47.md#mod-128) | Low | superseded | four-steps' chunk-start part runs the generator directly instead of through wf testdata | docs/workflow/four-steps.md:76 |
| [NAME-011](closed/2026-W47.md#name-011) | Info | superseded | The kit's test-data-designer template still says plugin in one line | freeorbit-workflow plugins/testdata/agents/test-data-designer.md:77 |
| [MOD-131](closed/2026-W47.md#mod-131) | Info | superseded | The hooks' prepare builds, caches, and starts services in one untested body | tools/testdata/app-hooks.mjs:36-92 |
| [SEC-064](closed/2026-W47.md#sec-064) | Low | superseded | The guard blocks on a crash only through onFailure | kit plugins/core/hooks/guard.mjs main(), hooks.json:13 |
| [SEC-065](closed/2026-W47.md#sec-065) | Low | superseded | The guard's secret check covers Read, not Grep or Glob | kit plugins/core/hooks/guard.mjs:144-152 |
| [MOD-133](closed/2026-W47.md#mod-133) | Low | superseded | The secret-file patterns are written three times, and differ | kit guard.mjs:37, lib/ai.mjs:20-24, .claude/settings.json:4-9 |
| [TEST-013](closed/2026-W47.md#test-013) | Low | superseded | The tester cannot list .cache/e2e itself, and Grep, Glob, and WebSearch are untested | kit guard.mjs:124, test/guard.test.mjs:38 |
| [TEST-014](closed/2026-W47.md#test-014) | Low | superseded | The doc:check wiring of the table-cell check has no test | kit lib/docs/check.mjs:104-119 |
| [MOD-134](closed/2026-W47.md#mod-134) | Low | superseded | captionLines runs twice per brief row, and item is shadowed | kit lib/screens/run.mjs:557-558 |
| [SEC-066](closed/2026-W47.md#sec-066) | Medium | superseded | The chunk argument reached sh -c unquoted in wf ready and done | kit lib/tracks.mjs:60,73 |
| [ERR-026](closed/2026-W47.md#err-026) | Medium | superseded | wf done quick passed committed app code when the merge base was missing | kit lib/tracks.mjs:28-29 |
| [TEST-015](closed/2026-W47.md#test-015) | Low | superseded | changedFiles, the area track, and a hostile chunk had no test | kit test/tracks.test.mjs |
| [ERR-027](closed/2026-W47.md#err-027) | Info | superseded | quickPaths' *.md matched only top-level Markdown | kit lib/defaults.mjs tracks.quickPaths |
| [MOD-135](closed/2026-W47.md#mod-135) | Low | superseded | steps() holds about 70 lines with chained ternaries | kit lib/tracks.mjs:54-122 |
| [MOD-136](closed/2026-W47.md#mod-136) | Low | superseded | The kit's AGENTS.md hard-coded log paths the config sets | kit docs/root/AGENTS.md |
| [ERR-028](closed/2026-W47.md#err-028) | Low | superseded | A {{key}} with a digit or dash was left unfilled without an error | kit lib/docsync.mjs fill |
| [ERR-029](closed/2026-W47.md#err-029) | Info | superseded | A config value with a line break could write marker lines into a synced doc | kit lib/docsync.mjs fill, lib/index.mjs |
| [TEST-016](closed/2026-W47.md#test-016) | Low | superseded | Several sync and index paths had no test | kit test/docsync.test.mjs |
| [MOD-137](closed/2026-W47.md#mod-137) | Info | superseded | The roles block was cut with a regex built from unescaped constants | kit lib/docsync.mjs planDocs |
| [CMT-028](closed/2026-W47.md#cmt-028) | Info | superseded | The kit's tools table lost the Linux only link on systemd-run, and the picture rule assumed the design plugin | kit docs/workflow/tools.md, docs/root/AGENTS.md |
| [MOD-138](closed/2026-W47.md#mod-138) | Low | superseded | Freeorbit's local security part collapsed each SEC rule's date into one sentence | docs/workflow/code-standards.md security part |
| [ERR-030](closed/2026-W47.md#err-030) | Low | superseded | The threat-model check passed silently with no Architecture column | kit lib/docs/check.mjs checkThreatModel |
| [MOD-139](closed/2026-W47.md#mod-139) | Info | superseded | The threat-model template's link only works one folder below docs | kit templates/threat-model.md |
| [CMT-029](closed/2026-W47.md#cmt-029) | Info | superseded | A synced doc with no parts said to edit its wf:local parts | kit lib/docsync.mjs render |
| [ERR-032](closed/2026-W47.md#err-032) | Low | superseded | wf tools passed with a list that yielded no tools | kit lib/tools.mjs runTools |
| [ERR-033](closed/2026-W47.md#err-033) | Low | superseded | A failing git config in wf hooks install failed the package install | kit lib/hooks.mjs install |
| [SEC-067](closed/2026-W47.md#sec-067) | Low | superseded | check.logs could point outside the project | kit lib/checks.mjs runChecks |
| [CMT-030](closed/2026-W47.md#cmt-030) | Info | superseded | branches.md did not say a new scope must be in the config before its branch | kit docs/workflow/branches.md |
| [TEST-017](closed/2026-W47.md#test-017) | Low | superseded | The shim, wf tools, the hooks command, and a bad protected pattern had no test | kit test/scripts.test.mjs |
| [SEC-068](closed/2026-W47.md#sec-068) | Medium | superseded | wf init could write outside the project from a path in the answers | kit lib/init.mjs answerProblems, writeStarter |
| [ERR-034](closed/2026-W47.md#err-034) | Medium | superseded | A bad package.json or settings file stopped init after it had written the docs | kit lib/init.mjs writeStarter |
| [ERR-035](closed/2026-W47.md#err-035) | Low | superseded | init's starter files followed the answers when the project already had a config, and doubled ignore lines | kit lib/init.mjs writeStarter, withIgnore |
| [ERR-036](closed/2026-W47.md#err-036) | Low | superseded | ai.tools was not checked, and leftover OpenCode files went unreported | kit lib/init.mjs, lib/doctor.mjs |
| [ERR-037](closed/2026-W47.md#err-037) | Low | superseded | A detached HEAD passed the tracks' branch check | kit lib/tracks.mjs onBranch |
| [TEST-018](closed/2026-W47.md#test-018) | Low | superseded | The png short-circuit, the fenced-code skip, and init's refusals had no test | kit test/ |
| [SEC-069](closed/2026-W47.md#sec-069) | Medium | superseded | The ruleset's admin bypass was 'always', wider than merging a sole reviewer's pull request | kit lib/github.mjs ruleset |
| [CMT-031](closed/2026-W47.md#cmt-031) | Low | superseded | The admin bypass did not say it fits only an organization's repository | kit lib/defaults.mjs REASONS |
| [TEST-019](closed/2026-W47.md#test-019) | Low | superseded | Init's GitHub sync failing, roles lines with no email or handle, and the solo case had no test | kit test/init.test.mjs |
| [SEC-070](closed/2026-W47.md#sec-070) | Medium | superseded | The web kind's db ran any SQL and psql backslash commands, with the address in argv | kit lib/app/driver.mjs db |
| [SEC-071](closed/2026-W47.md#sec-071) | Medium | superseded | The driver could attach to another Chromium on the debugging port | kit lib/app/driver.mjs startWeb, chromiumArgs |
| [SEC-072](closed/2026-W47.md#sec-072) | Low | superseded | The browser profile under /tmp was not checked as the user's own | kit lib/app/driver.mjs startWeb |
| [SEC-073](closed/2026-W47.md#sec-073) | Low | superseded | The page picker matched an origin by prefix and fell back to any http page | kit lib/app/driver.mjs connectChromium |
| [ERR-038](closed/2026-W47.md#err-038) | Low | superseded | A failed web start left units running, and go swallowed page errors | kit lib/app/driver.mjs startWeb, navigate, webProcessRssMb |
| [TEST-020](closed/2026-W47.md#test-020) | Low | superseded | The page picker and db had no test, and phone rendering was lost across commands | kit lib/app/driver.mjs connectChromium, test/app.test.mjs |
| [TEST-021](closed/2026-W47.md#test-021) | Low | superseded | The OpenCode filter had no test for the fallback, a disabled plugin's agent, or a project path | kit test/ai.test.mjs |
| [ERR-039](closed/2026-W47.md#err-039) | Low | superseded | A malformed .claude/settings.json made ai:sync turn every kit plugin on | kit lib/ai.mjs enabledPlugins |
| [MOD-141](closed/2026-W47.md#mod-141) | Low | superseded | ai:sync dropped any opencode.json path under the kit's plugins folder | kit lib/ai.mjs reconcile |
| [CMT-032](closed/2026-W47.md#cmt-032) | Info | superseded | plan()'s doc comment omitted what it now returns | kit lib/ai.mjs plan |
| [TEST-022](closed/2026-W47.md#test-022) | Low | superseded | A short, empty, or non-PNG picture had no test in the PNG frame check | kit lib/design/index.mjs, test/design.test.mjs |
| [ERR-040](closed/2026-W47.md#err-040) | Low | superseded | The PNG check read only 'PNG' at bytes 1 to 3 | kit lib/design/index.mjs pngSize |
| [ERR-041](closed/2026-W47.md#err-041) | Low | superseded | wf design check passed with no pictures, and read whole files or threw on a folder | kit lib/design/index.mjs checkPictures |
| [TEST-023](closed/2026-W47.md#test-023) | Low | superseded | Nothing checked that real configs pass the schema | kit lib/configdoc.mjs, test/settings.test.mjs |
| [TEST-024](closed/2026-W47.md#test-024) | Info | superseded | A top-level $schema had no unknownKeys test | kit lib/config.mjs unknownKeys |
| [TEST-025](closed/2026-W47.md#test-025) | Low | superseded | No test showed a bad launch.json stops init before any write | kit test/init.test.mjs |
| [ERR-042](closed/2026-W47.md#err-042) | Low | superseded | A launch.json holding a JSON array or null crashed init with a TypeError | kit lib/design/view.mjs withViewServer |
| [MOD-142](closed/2026-W47.md#mod-142) | Info | superseded | The sheet address said localhost while the server binds 127.0.0.1 | kit lib/design/view.mjs viewAddress |
| [ERR-043](closed/2026-W47.md#err-043) | Low | superseded | A lane named like an object key, such as 1-constructor, crashed wf ready | kit lib/tracks.mjs steps |
| [ERR-044](closed/2026-W47.md#err-044) | Low | superseded | A Waits on cell of 'None.' or a dash read as a row name | kit lib/lanes.mjs waitsOn |
| [ERR-045](closed/2026-W47.md#err-045) | Low | superseded | A lane could wait on itself | kit lib/lanes.mjs laneProblems |
| [MOD-143](closed/2026-W47.md#mod-143) | Low | superseded | Started lanes were the first two build-order groups by position | kit lib/lanes.mjs laneProblems |
| [SEC-074](closed/2026-W47.md#sec-074) | Low | superseded | --agreed was accepted outside a lane's wf done | kit lib/tracks.mjs runTrack |
| [CMT-033](closed/2026-W47.md#cmt-033) | Info | superseded | steps()'s doc comment sat above LANE_ASKS | kit lib/tracks.mjs |
| [TEST-026](closed/2026-W47.md#test-026) | Low | superseded | The lane checks had no test through doc:check, nor for the waits skip or a missing contract row | kit test/lanes.test.mjs |
| [ERR-046](closed/2026-W47.md#err-046) | Medium | superseded | The kit's storyboard check read only tracked files, where the old extension read the disk | kit lib/design/docchecks.mjs |
| [MOD-144](closed/2026-W47.md#mod-144) | Low | superseded | A frame in the wrong folder was also reported as missing its picture | kit lib/design/docchecks.mjs |
| [TEST-027](closed/2026-W47.md#test-027) | Low | superseded | The frame checks had no test for a png in the wrong section, a name in two folders, or a storyboard on disk | kit test/docchecks.test.mjs |
| [CMT-034](closed/2026-W47.md#cmt-034) | Info | superseded | Why an empty screen list skips the storyboard was not said | kit lib/design/docchecks.mjs |
| [MOD-146](closed/2026-W47.md#mod-146) | High | superseded | The auto runner picked systemd when it was installed but no user manager ran | kit lib/app/runner.mjs runnerKind |
| [ERR-047](closed/2026-W47.md#err-047) | Medium | superseded | The process runner's stop did not wait for the group to exit | kit lib/app/runner.mjs processRunner stop |
| [ERR-048](closed/2026-W47.md#err-048) | Medium | superseded | A stale or reused pid file could have the process runner signal an unrelated group | kit lib/app/runner.mjs processRunner pid |
| [TEST-028](closed/2026-W47.md#test-028) | Low | superseded | The process runner's stop test passed without the process dying | kit test/platform.test.mjs |
| [MOD-148](closed/2026-W47.md#mod-148) | Low | superseded | wf app stop, status, and logs needed a browser installed | kit lib/app/driver.mjs appSettings |
| [STD-014](closed/2026-W47.md#std-014) | Low | superseded | app.web.sandbox read as covering every Chromium launch | kit lib/settings.mjs, web-app-testing SKILL.md |
| [MOD-147](closed/2026-W47.md#mod-147) | Low | superseded | An exited unit not yet reaped looked active | kit lib/app/runner.mjs processRunner active |
| [ERR-049](closed/2026-W47.md#err-049) | Medium | superseded | wf try skipped stop when prepare failed, and a signal while starting left servers and GreenMail running | kit lib/try/index.mjs tryOnce |
| [ERR-050](closed/2026-W47.md#err-050) | Medium | superseded | Closing a try window stopped an agent's stand-in model and screen GreenMail | tools/testdata/app-hooks.mjs stop |
| [ERR-051](closed/2026-W47.md#err-051) | Medium | superseded | wf try --keep on a half-built folder opened an empty app | kit lib/try/index.mjs tryOnce |
| [ERR-052](closed/2026-W47.md#err-052) | Medium | superseded | A no answer was lost from wf try's repeat command | kit lib/try/index.mjs againCommand |
| [SEC-075](closed/2026-W47.md#sec-075) | Medium | superseded | wf try for a Tauri app would open real data off Linux | kit lib/try/open.mjs openApp |
| [ERR-053](closed/2026-W47.md#err-053) | Low | superseded | A web server with no url that failed to start was silent | kit lib/try/open.mjs openApp |
| [ERR-054](closed/2026-W47.md#err-054) | Low | superseded | wf try sent SIGTERM to the servers and did not wait | kit lib/try/open.mjs openApp |
| [ERR-055](closed/2026-W47.md#err-055) | Low | superseded | An archive for an app scenario with no plugin gave a confusing error | tools/testdata/try-hooks.mjs plan |
| [SEC-076](closed/2026-W47.md#sec-076) | Low | superseded | A relative app.try.home resolved against the current folder | kit lib/try/index.mjs tryHome |
| [MOD-149](closed/2026-W47.md#mod-149) | Info | superseded | wf try matched inherited answer keys, and asked cargo for the profiles three times a run | kit lib/try/index.mjs, tools/testdata/try-hooks.mjs |
| [MOD-154](closed/2026-W47.md#mod-154) | Medium | superseded | Kit: lib/app/driver.mjs is 905 lines, and driver() is one 661-line closure | freeorbit-workflow/lib/app/driver.mjs:226 |
| [MOD-155](closed/2026-W47.md#mod-155) | Medium | superseded | Kit: the web start, server wait, browser flags, and helpers are written two or three times | freeorbit-workflow/lib/try/open.mjs:19 |
| [MOD-156](closed/2026-W47.md#mod-156) | Medium | superseded | Kit: three DevTools clients, and the design one has no timeout and drops page errors | freeorbit-workflow/lib/design/chromium.mjs:56 |
| [MOD-157](closed/2026-W47.md#mod-157) | Low | superseded | Kit: runBoard is 119 lines and plan is 99 | freeorbit-workflow/lib/board/index.mjs:469 |
| [MOD-158](closed/2026-W47.md#mod-158) | Low | superseded | Kit: small shared helpers copied between modules | freeorbit-workflow/lib/decisions.mjs:46 |
| [MOD-159](closed/2026-W47.md#mod-159) | Low | superseded | Kit: two directory locks in driver.mjs, the second untested and swallowing errors | freeorbit-workflow/lib/app/driver.mjs:477 |
| [MOD-160](closed/2026-W47.md#mod-160) | Low | superseded | Kit: bin/wf.mjs holds feature logic that belongs in lib | freeorbit-workflow/bin/wf.mjs:269 |
| [MOD-161](closed/2026-W47.md#mod-161) | Low | superseded | Kit: lib/ has 26 top-level code files | freeorbit-workflow/lib/config.mjs:1 |
| [MOD-162](closed/2026-W47.md#mod-162) | Low | superseded | Kit: lib/board/index.mjs re-exports for the tests only | freeorbit-workflow/lib/board/index.mjs:37 |
| [TEST-030](closed/2026-W47.md#test-030) | Medium | superseded | Kit: the structure and deps scan scripts have no tests | freeorbit-workflow/plugins/review/scripts/structure-scan.py:62 |
| [ERR-058](closed/2026-W47.md#err-058) | Low | superseded | Kit: lib/screens/run.mjs keeps project and run state in module-level mutables | freeorbit-workflow/lib/screens/run.mjs:62 |
| [ERR-059](closed/2026-W47.md#err-059) | Low | superseded | Kit: failure paths in the review and screen scripts that mislead or stick | freeorbit-workflow/plugins/review/scripts/ledger.py:299 |
| [CMT-038](closed/2026-W47.md#cmt-038) | Low | superseded | Kit: comments that sit on the wrong function or no longer hold in board and driver | freeorbit-workflow/lib/board/index.mjs:161 |
| [CMT-039](closed/2026-W47.md#cmt-039) | Low | superseded | Kit: exported functions with no comment or a comment on the wrong symbol | freeorbit-workflow/lib/app/runner.mjs:25 |
| [CMT-040](closed/2026-W47.md#cmt-040) | Low | superseded | Kit: docs that no longer hold | freeorbit-workflow/README.md:12 |
| [NAME-013](closed/2026-W47.md#name-013) | Low | superseded | Kit: lib/index.mjs is not lib's entry, and settings names two things | freeorbit-workflow/lib/index.mjs:1 |
| [SEC-077](closed/2026-W47.md#sec-077) | Medium | superseded | Kit: the e2e tester's Bash guard checks path text the shell then expands | freeorbit-workflow/plugins/core/hooks/guard.mjs:44 |
| [SEC-078](closed/2026-W47.md#sec-078) | Medium | superseded | Kit: the guard's --real and db/logs/reset checks are bypassed by quoting | freeorbit-workflow/plugins/core/hooks/guard.mjs:114 |
| [SEC-079](closed/2026-W47.md#sec-079) | Medium | superseded | Kit: wf app screenshot paths write anywhere the user can write | freeorbit-workflow/lib/app/driver.mjs:716 |
| [SEC-080](closed/2026-W47.md#sec-080) | Medium | superseded | Kit: the generated board-sync workflow runs unpinned actions beside the monday token | freeorbit-workflow/lib/github.mjs:143 |
| [SEC-081](closed/2026-W47.md#sec-081) | Medium | superseded | Kit: client comments from monday reach a full-tool session unmarked and unbounded | freeorbit-workflow/lib/board/feedback.mjs:48 |
| [SEC-082](closed/2026-W47.md#sec-082) | Low | superseded | Kit: the guard checks path strings, not what Glob, Grep, or a link reach | freeorbit-workflow/plugins/core/hooks/guard.mjs:161 |
| [SEC-083](closed/2026-W47.md#sec-083) | Low | superseded | Kit: picture labels reach ImageMagick's label: and -annotate unchecked | freeorbit-workflow/lib/design/annotate.mjs:74 |
| [SEC-084](closed/2026-W47.md#sec-084) | Info | superseded | Kit: gitleaks reports the synthetic test token in five test files | freeorbit-workflow/test/board-frames.test.mjs:109 |
| [MOD-113](closed/2026-W47.md#mod-113) | Low | verified | app-testing guesses from test-env values when to start the stand-in, and misses the catalog key | .claude/skills/app-testing/scripts/app.mjs:379 |
| [MOD-115](closed/2026-W47.md#mod-115) | Low | verified | The debug model list is replaced in two places | crates/core/src/ai/models.rs:113 |
| [MOD-116](closed/2026-W47.md#mod-116) | Low | verified | The catalog JSON shape is read and written by hand | crates/core/src/ai/models.rs:131 |
| [MOD-119](closed/2026-W47.md#mod-119) | Low | verified | The controls check walks the frames folder itself | tools/design/controls.mjs:183 |
| [MOD-120](closed/2026-W47.md#mod-120) | Info | verified | Settings styles .address in two blocks | apps/desktop/src/routes/settings/Settings.module.css:18 |
| [SEC-063](closed/2026-W47.md#sec-063) | Low | verified | The kit deploy key stays configured for the rest of each job, and the build header says the job holds no secrets | .github/workflows/build.yml:87 |
| [MOD-129](closed/2026-W47.md#mod-129) | Info | verified | freeorbit.code-workspace is gitignored but still tracked | .gitignore:48, freeorbit.code-workspace:7 |
| [MOD-041](closed/2026-W47.md#mod-041) | Low | verified | copy_pass is 136 lines | plugins/uplink/backend/src/moving/copy/run.rs:41 |
| [MOD-173](closed/2026-W47.md#mod-173) | Info | verified | absorb is 79 lines and updates each organization's fields inline | plugins/uplink/backend/src/services/scan/organizations/mod.rs:71 |
| [DEP-010](closed/2026-W47.md#dep-010) | Info | accepted-risk | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [UI-013](closed/2026-W47.md#ui-013) | Low | verified | The flag mark says a guide is listed in Check existing when it is not | plugins/uplink/ui/src/pages/accounts/guide/Flag.tsx:48 |
| [UI-014](closed/2026-W47.md#ui-014) | Low | verified | Counts say guides but count services | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:64 |
| [TEST-040](closed/2026-W47.md#test-040) | Low | verified | The own-task reply rules and the Delete ask toggle have no unit tests | plugins/uplink/backend/src/services/guides/reply.rs:504 |
| [NAME-004](closed/2026-W47.md#name-004) | Low | verified | Ask has four meanings in the assistant code | crates/core/src/ai/proposal.rs:71 |
| [MOD-233](closed/2026-W47.md#mod-233) | Info | verified | The next-part labels are listed a second time | plugins/uplink/ui/src/parts/NextPart.tsx:7 |
| [CMT-061](closed/2026-W47.md#cmt-061) | Info | verified | Four public test-data functions have no comment | plugins/uplink/tools/testdata/src/assess/imap.rs:170 |
| [MOD-051](closed/2026-W47.md#mod-051) | Low | verified | A new plugin in test data also touches the stamp list and writes four stub entry points | tools/testdata/src/stamp.rs:16 |
| [TYPES-002](closed/2026-W47.md#types-002) | Low | verified | Watched table and topic names are typed by hand on the client | packages/plugin-client/src/changes.ts:21 |
| [TEST-046](closed/2026-W47.md#test-046) | Low | verified | useLive's 500 ms gap and trailing read have no test | packages/plugin-client/src/live.ts:21 |
| [MOD-185](closed/2026-W47.md#mod-185) | Low | verified | A request's history is worded in Rust for the export and again in TypeScript, and they differ | plugins/downlink/backend/src/export.rs:130 |
| [MOD-230](closed/2026-W47.md#mod-230) | Low | verified | The fold-once cache for the shipped list is written twice and folds differently | plugins/downlink/backend/src/companies/list.rs:58 |
| [MOD-186](closed/2026-W47.md#mod-186) | Low | verified | Downlink's backend test helpers are copied, and the shared ones sit in the export module | plugins/downlink/backend/src/requests/mod.rs:600 |
| [MOD-214](closed/2026-W47.md#mod-214) | Low | verified | The test-data tool's run is 162 lines and repeats argument parsing | tools/testdata/src/main.rs:47 |
| [NAME-014](closed/2026-W47.md#name-014) | Low | verified | Test data imports the Uplink crate as gmail | tools/testdata/src/uplink/live_states.rs:8 |
| [ERR-023](closed/2026-W47.md#err-023) | Low | verified | The download can stay running after a failed start | crates/core/src/ai/models.rs:543 |
| [MOD-114](closed/2026-W47.md#mod-114) | Low | verified | The plain-file-name check is written twice, with no test | crates/core/src/ai/models.rs:122 |
| [MOD-234](closed/2026-W47.md#mod-234) | Low | verified | The icon-and-input search field is built and styled three times | plugins/uplink/ui/src/pages/accounts/checklist/Checklist.module.css:43 |
| [CMT-060](closed/2026-W47.md#cmt-060) | Info | verified | The assistant panel's key comment sits above the pane handle | apps/desktop/src/shell/Shell.tsx:63 |
| [MOD-235](closed/2026-W47.md#mod-235) | Low | verified | Shell finds the assistant panel through DOM sibling order | apps/desktop/src/shell/Shell.tsx:75 |
| [MOD-236](closed/2026-W47.md#mod-236) | Low | verified | The model download percent is worked out twice | crates/core/src/ai/models.rs:126 |
| [MOD-207](closed/2026-W47.md#mod-207) | Low | verified | crates/core/src/ai has five files about the downloaded model with no group | crates/core/src/ai/models.rs:1 |
| [NAME-016](closed/2026-W47.md#name-016) | Low | verified | Module and component names no longer say what they hold | plugins/uplink/backend/src/services/guides/flags.rs:1 |
| [MOD-238](closed/2026-W47.md#mod-238) | Low | verified | lists is 102 lines | plugins/uplink/backend/src/services/guides/list.rs:191 |
| [CMT-062](closed/2026-W47.md#cmt-062) | Info | verified | Reads::read has no doc comment | plugins/uplink/backend/src/services/guides/list.rs:172 |
| [MOD-201](closed/2026-W47.md#mod-201) | Low | verified | One Guides view reads the checklist three times and the found guides three times | plugins/uplink/backend/src/services/guides/view.rs:67 |
| [MOD-229](closed/2026-W47.md#mod-229) | Low | verified | watch_proposal rows are read into an Org twice, and watch SQL still sits outside store.rs | plugins/uplink/backend/src/finish/watch/mod.rs:239 |
| [MOD-228](closed/2026-W47.md#mod-228) | Low | verified | My own card is no one to tell is decided twice, in two different ways | plugins/uplink/backend/src/tell/mod.rs:278 |
| [UI-016](closed/2026-W47.md#ui-016) | Low | verified | The watch step's two busy labels read one checking flag that covers both jobs | plugins/uplink/backend/src/finish/watch/mod.rs:119 |
| [MOD-209](closed/2026-W47.md#mod-209) | Low | verified | The own-task query and the found-guide label are each written twice | plugins/uplink/backend/src/services/guide/tasks.rs:143 |
| [MOD-204](closed/2026-W47.md#mod-204) | Low | verified | The URL checks are written in several places | plugins/uplink/backend/src/services/guides/reply.rs:329 |
| [MOD-179](closed/2026-W47.md#mod-179) | Info | verified | Mailbox-name encoding is applied at each IMAP call site | plugins/uplink/backend/src/imap.rs:294 |
| [MOD-240](closed/2026-W47.md#mod-240) | Low | verified | The Tell tab's watched tables are a hand-kept copy of what tell::state reads | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:22 |
| [TEST-047](closed/2026-W47.md#test-047) | Low | verified | Memoized row comparators list each field by hand, untested | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:190 |
| [MOD-202](closed/2026-W47.md#mod-202) | Low | verified | The Guides UI repeats backend wording and rules | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:4 |
| [MOD-174](closed/2026-W47.md#mod-174) | Info | verified | The same .nowrap rule is written in two modules | apps/desktop/src/parts/DialogText.module.css:29 |
| [MOD-206](closed/2026-W47.md#mod-206) | Low | verified | Other components over 100 lines that the ledger does not hold | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:94 |
| [MOD-231](closed/2026-W47.md#mod-231) | Low | verified | Two more components over 100 lines | apps/desktop/src/shell/HandoverDialog.tsx:26 |
| [MOD-218](closed/2026-W47.md#mod-218) | Low | verified | FoundGuide grows past the function limit | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:41 |
| [MOD-205](closed/2026-W47.md#mod-205) | Low | verified | Guides tab components are over 100 lines | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:41 |
| [MOD-194](closed/2026-W47.md#mod-194) | Low | verified | ClaudeGroup mixes three screens in one 139-line component | apps/desktop/src/routes/settings/ClaudeGroup.tsx:33 |
| [MOD-190](closed/2026-W47.md#mod-190) | Low | verified | LetterStep is over 100 lines again | plugins/downlink/ui/src/pages/requests/letter/LetterStep.tsx:16 |
| [MOD-054](closed/2026-W47.md#mod-054) | Low | verified | FinishRetire holds three screens in one 142-line body | plugins/uplink/ui/src/pages/finish/FinishRetire.tsx:12 |
| [MOD-042](closed/2026-W47.md#mod-042) | Low | verified | Prepare and Move are over the line | plugins/uplink/ui/src/pages/prepare/Prepare.tsx:43 |
| [MOD-110](closed/2026-W47.md#mod-110) | Low | verified | Long hooks and components mix state, pollers, and handlers in one body | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:9 |
| [MOD-046](closed/2026-W47.md#mod-046) | Low | verified | Settings keeps Appearance and Storage inline while its other groups are their own files | apps/desktop/src/routes/settings/Settings.tsx:92 |
| [MOD-153](closed/2026-W47.md#mod-153) | Info | verified | The ui-kit Select is one long component | packages/ui-kit/src/controls/Select/Select.tsx:20 |
| [MOD-239](closed/2026-W47.md#mod-239) | Low | verified | FinishWatch is 110 lines | plugins/uplink/ui/src/pages/finish/FinishWatch.tsx:14 |
| [MOD-241](closed/2026-W47.md#mod-241) | Low | verified | FindNew and Requests stay over 100 lines after the memo glue | plugins/uplink/ui/src/pages/accounts/guides/FindNew.tsx:22 |
| [MOD-243](closed/2026-W47.md#mod-243) | Low | verified | The page-size estimate is written twice, with a bare 4 for characters a token | crates/core/src/ai/claude/task.rs:255 |
| [TEST-048](closed/2026-W47.md#test-048) | Info | verified | Plugin tests check the replace dialog's English sentences instead of its shape | plugins/uplink/tools/testdata/src/plugin_tests/guide_proposal.rs:259 |
| [PERF-034](closed/2026-W47.md#perf-034) | Low | verified | A pane drag writes storage and redraws the shell on every pointer move | packages/ui-kit/src/layout/PaneHandle/PaneHandle.tsx:60 |
| [PERF-036](closed/2026-W47.md#perf-036) | Low | verified | The Guides view scans every found guide per run row, and every row per waiting service | plugins/uplink/backend/src/services/guides/view.rs:86 |
| [PERF-035](closed/2026-W47.md#perf-035) | Medium | verified | Every checklist read parses every found guide's JSON to get a set of organization keys | plugins/uplink/backend/src/services/guide/mod.rs:463 |
| [PERF-014](closed/2026-W47.md#perf-014) | Low | verified | Long lists draw every row and regroup on every render (Requests, Find new) | plugins/downlink/ui/src/pages/requests/Requests.tsx:62 |
| [PERF-012](closed/2026-W47.md#perf-012) | Medium | verified | Contacts cross IPC on every poll of three Uplink pages, and the Tell tab redraws every row | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:45 |
| [PERF-030](closed/2026-W47.md#perf-030) | High | verified | The Tell tab re-reads, re-sends, and redraws every contact on any Uplink write | plugins/uplink/ui/src/pages/accounts/tell/useTell.ts:70 |
| [PERF-009](closed/2026-W47.md#perf-009) | Low | verified | A masked chat reply is refilled from the start on every streamed token | crates/core/src/ai/chat.rs:96 |
| [PERF-029](closed/2026-W47.md#perf-029) | Medium | verified | The chat's words wait at least 150 ms before the panel hears of them, then come at most twice a second | crates/core/src/ai/chat.rs:57 |
| [PERF-021](closed/2026-W47.md#perf-021) | Low | verified | Tool servers are listed one after another, and the hang-up has no time limit | crates/core/src/ai/tool_server.rs:197 |
| [PERF-028](closed/2026-W47.md#perf-028) | High | verified | Every pause check during a scan locks the app database and runs a query, once per message | crates/core/src/jobs/mod.rs:240 |
| [SEC-060](closed/2026-W47.md#sec-060) | Info | verified | A debug test catalog puts its model id, file name, and runner build into paths unchecked | crates/core/src/ai/models.rs:131 |
| [DEP-024](closed/2026-W47.md#dep-024) | Low | verified | lettre 0.11.23: a bare LF or CR in a body is not dot-stuffed | RUSTSEC-2026-0561 |
| [DEP-023](closed/2026-W47.md#dep-023) | Medium | verified | lettre 0.11.23: a whitespace-only EHLO reply makes the client panic | RUSTSEC-2026-0562 |
| [DEP-022](closed/2026-W47.md#dep-022) | Medium | verified | lettre 0.11.23: an address with a quoted local part is delivered to a different mailbox | RUSTSEC-2026-0563 |
| [DEP-020](closed/2026-W47.md#dep-020) | High | verified | lettre 0.11.23: an SMTP reply with no end fills memory | RUSTSEC-2026-0565 |
| [DEP-019](closed/2026-W47.md#dep-019) | High | verified | lettre 0.11.23: on a STARTTLS connection, someone on the network can forge SMTP replies | RUSTSEC-2026-0560 |
| [SEC-098](closed/2026-W47.md#sec-098) | Medium | verified | A run's cap is checked against 6 to 10 cent estimates, while one task can cost many times that | plugins/uplink/backend/src/services/guides/run.rs:242 |
| [MOD-242](closed/2026-W47.md#mod-242) | Low | rejected | Three Uplink UI files past 400 lines after the split | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:1 |
| [PERF-037](closed/2026-W47.md#perf-037) | Low | accepted-cost | Accounts compares each read as JSON to skip an unchanged redraw | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:55 |
| [PERF-020](closed/2026-W47.md#perf-020) | Low | accepted-cost | Downlink export runs about six queries per request after reading them all | plugins/downlink/backend/src/export.rs:50 |
| [PERF-013](closed/2026-W47.md#perf-013) | Low | accepted-cost | A streaming chat re-sends and re-parses the whole conversation every 200 ms | apps/desktop/src/shell/assistant/useAssistantPanel.ts:40 |
| [PERF-010](closed/2026-W47.md#perf-010) | Low | accepted-cost | The app ships one 708 KB script plus woff fonts no webview loads | apps/desktop/src/main.tsx:3 |
| [STD-015](closed/2026-W47.md#std-015) | Low | accepted-risk | Kit: a sign-off bypass line can be forged with an admin's handle | freeorbit-workflow/lib/signoffs.mjs:61 |
| [UI-017](closed/2026-W47.md#ui-017) | Low | verified | The header gap for the assistant button is a fixed inline style | apps/desktop/src/shell/Shell.tsx:45 |
| [CMT-059](closed/2026-W47.md#cmt-059) | Low | verified | Comments still say poll where a read now follows change events | crates/core/src/ai/models.rs:332 |
| [ERR-079](closed/2026-W47.md#err-079) | Low | verified | The shipped-list parser is public and returns a bare String | plugins/downlink/backend/src/companies/list.rs:117 |
| [ERR-078](closed/2026-W47.md#err-078) | Low | verified | A change-notifier thread that fails to start is dropped without a word | crates/core/src/changes.rs:50 |
| [ERR-077](closed/2026-W47.md#err-077) | Medium | verified | The assistant panel keeps the last plugin's chat reads when the plugin changes | apps/desktop/src/shell/assistant/useAssistantPanel.ts:35 |
| [PERF-032](closed/2026-W47.md#perf-032) | Low | verified | Pick all and pick write one uncached statement per contact | plugins/uplink/backend/src/tell/mod.rs:425 |
| [PERF-031](closed/2026-W47.md#perf-031) | Low | verified | The scan's save prepares its insert again for every organization | plugins/uplink/backend/src/services/scan/mod.rs:314 |
| [DEP-021](closed/2026-W47.md#dep-021) | High | verified | lettre 0.11.23: a contact's display name with CR or LF crashes the send job | RUSTSEC-2026-0564 |
| [PERF-033](closed/2026-W47.md#perf-033) | Low | accepted-cost | The copy's progress message changes at every checkpoint, so the report throttle no longer applies | plugins/uplink/backend/src/moving/copy/run.rs:67 |
| [PERF-006](closed/2026-W47.md#perf-006) | Medium | verified | Polling where an event would do: chat's first words up to 1.5 s late, idle pages re-run whole lists every 5 s | apps/desktop/src/shell/assistant/useAssistantPanel.ts:40 |
| [STYLE-001](closed/2026-W47.md#style-001) | Info | verified | Import lists collapsed onto single 150-250 character lines | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:3 |
| [ERR-069](closed/2026-W47.md#err-069) | Low | verified | Whether the last run's summary was seen is reset on every mount | plugins/uplink/ui/src/pages/accounts/guides/GuidesTab.tsx:48 |
| [MOD-200](closed/2026-W47.md#mod-200) | Medium | verified | Four places decide what our guide holds for a task and its checked date, and they disagree | plugins/uplink/backend/src/services/guide/mod.rs:226 |
| [TEST-041](closed/2026-W47.md#test-041) | Low | verified | No test shows two apps keeping separate days, or a job's context carrying its app's day | crates/core/src/lib.rs:263 |
| [PERF-005](closed/2026-W47.md#perf-005) | High | verified | Scan status reloads every organization and sends every row's domains and addresses on each poll and tick | plugins/uplink/backend/src/services/scan/mod.rs:388 |
| [PERF-008](closed/2026-W47.md#perf-008) | Low | verified | Company search folds all 5,000 names on every keystroke | plugins/downlink/backend/src/companies/list.rs:93 |
| [PERF-019](closed/2026-W47.md#perf-019) | Low | verified | Opening one service guide reads every found guide, flag, check, and placement | plugins/uplink/backend/src/services/guide/mod.rs:322 |
| [ERR-068](closed/2026-W47.md#err-068) | Low | verified | Accounts and the Guides tab each poll and hold their own Guides view | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:49 |
| [MOD-221](closed/2026-W47.md#mod-221) | Low | verified | The hand-over dialog checks ticks with a linear array scan per item | apps/desktop/src/shell/HandoverDialog.tsx:123 |
| [PERF-023](closed/2026-W47.md#perf-023) | Medium | verified | useLive refetches as fast as writes arrive, with no minimum gap | packages/plugin-client/src/live.ts:1 |
| [PERF-024](closed/2026-W47.md#perf-024) | Low | verified | uplink_tell_summary builds the full Tell state and throws most of it away | plugins/uplink/backend/src/tell/mod.rs:1 |
| [PERF-025](closed/2026-W47.md#perf-025) | Low | verified | The change hook takes a global lock and allocates two Strings per row written | crates/core/src/changes.rs:1 |
| [PERF-026](closed/2026-W47.md#perf-026) | Low | verified | Watches wider than the data a page shows | packages/plugin-client/src/changes.ts:1 |
| [PERF-027](closed/2026-W47.md#perf-027) | Low | verified | The Reply comment promises per-line caching the code does not do | packages/ui-kit/src/content/Reply/Reply.tsx:83 |
| [MOD-226](closed/2026-W47.md#mod-226) | Low | verified | usePolled has no caller left, and the structure doc still lists it | packages/plugin-client/src/polling.ts:14 |
| [MOD-227](closed/2026-W47.md#mod-227) | Low | verified | The Tell summary rule and the visibility rule are each written twice | plugins/uplink/ui/src/pages/accounts/tell/tellStatus.ts:1 |
| [TYPES-001](closed/2026-W47.md#types-001) | Low | verified | Changed and the data-changed event name are typed twice by hand | packages/plugin-client/src/changes.ts:5 |
| [CMT-057](closed/2026-W47.md#cmt-057) | Low | verified | Two doc comments now sit on the wrong item | apps/desktop/src-tauri/src/lib.rs:293 |
| [CMT-058](closed/2026-W47.md#cmt-058) | Low | verified | Functions moved to finish/watch/store.rs lost their comments | plugins/uplink/backend/src/finish/watch/store.rs:20 |
| [NAME-018](closed/2026-W47.md#name-018) | Low | verified | Chats::tell uses a word the project means something else by | crates/core/src/ai/chat.rs:36 |
| [PERF-015](closed/2026-W47.md#perf-015) | Medium | verified | The mailbox watch re-reads every header in the new Inbox every 15 minutes | plugins/uplink/backend/src/finish/watch.rs:266 |
| [PERF-007](closed/2026-W47.md#perf-007) | Low | verified | IMAP passes copy each header line into new strings per message | plugins/uplink/backend/src/imap.rs:334 |
| [PERF-004](closed/2026-W47.md#perf-004) | High | verified | Gmail's read fetches each folder whole and checks pause between folders; the copy checks per 200 | plugins/uplink/backend/src/gmail_imap/mod.rs:343 |
| [CMT-056](closed/2026-W47.md#cmt-056) | Info | verified | Two doc comments are stacked on HEADER_BATCH and on propose | plugins/uplink/backend/src/imap.rs:95 |
| [MOD-225](closed/2026-W47.md#mod-225) | Info | verified | each_new_header repeats each_header's per-message steps and paging | plugins/uplink/backend/src/imap.rs:356 |
| [MOD-224](closed/2026-W47.md#mod-224) | Low | verified | watch.rs is 638 lines, over the 600-line limit | plugins/uplink/backend/src/finish/watch.rs:1 |
| [TEST-045](closed/2026-W47.md#test-045) | Low | verified | The new-mail read has no test for a changed UIDVALIDITY, a new sign-in, or a pause | plugins/uplink/tools/testdata/src/plugin_tests/finish.rs:127 |
| [ERR-076](closed/2026-W47.md#err-076) | Low | verified | A watch check saves its proposals and its read-to point in two commits, and counts now add | plugins/uplink/backend/src/finish/watch.rs:302 |
| [SEC-103](closed/2026-W47.md#sec-103) | Low | verified | The new-mail Inbox read can loop over a huge server-supplied UID range | plugins/uplink/backend/src/imap.rs:356 |
| [PERF-022](closed/2026-W47.md#perf-022) | High | verified | Guides ticks, a run's start, Mark checked, and Discard commit one row at a time | plugins/uplink/backend/src/services/guides/view.rs:158 |
| [PERF-018](closed/2026-W47.md#perf-018) | High | verified | Update check writes to the app database on the async runtime | apps/desktop/src-tauri/src/commands/update.rs:83 |
| [PERF-017](closed/2026-W47.md#perf-017) | Medium | verified | Moving a checklist row, and each watch proposal, commits one row at a time | plugins/uplink/backend/src/services/placement.rs:411 |
| [PERF-016](closed/2026-W47.md#perf-016) | Medium | verified | A model download writes progress to the app database on every network read | crates/core/src/ai/fetch.rs:116 |
| [PERF-003](closed/2026-W47.md#perf-003) | High | verified | A Gmail-source scan writes progress to the app database once per message | plugins/uplink/backend/src/gmail_imap/pass.rs:181 |
| [PERF-002](closed/2026-W47.md#perf-002) | High | verified | Job saves and checkpoints commit one row at a time | plugins/uplink/backend/src/takeout/mod.rs:376 |
| [PERF-001](closed/2026-W47.md#perf-001) | High | verified | Synchronous Tauri commands run on the main thread and wait on the plugin DB lock jobs hold | apps/desktop/src-tauri/src/commands/uplink/accounts.rs:23 |
| [TEST-044](closed/2026-W47.md#test-044) | Medium | verified | The async-command check passes async commands that read storage off the blocking pool | tools/check/commands-async.test.mjs:17 |
| [SEC-101](closed/2026-W47.md#sec-101) | Low | verified | Delete data and uninstall can run alongside other plugin commands | crates/core/src/plugin_host/lifecycle.rs:119 |
| [SEC-102](closed/2026-W47.md#sec-102) | Low | verified | Two model downloads can start at once and share one .part file | crates/core/src/ai/models.rs:372 |
| [ERR-074](closed/2026-W47.md#err-074) | Low | verified | The end of a Takeout read is written in several commits, the finished marker first | plugins/uplink/backend/src/takeout/mod.rs:284 |
| [ERR-075](closed/2026-W47.md#err-075) | Low | verified | Bare spawn_blocking calls show the user a raw task error | apps/desktop/src-tauri/src/commands/app.rs:133 |
| [MOD-222](closed/2026-W47.md#mod-222) | Low | verified | 157 of 158 command bodies start with the same line | apps/desktop/src-tauri/src/commands/uplink/accounts.rs:25 |
| [MOD-223](closed/2026-W47.md#mod-223) | Low | verified | An unused import in the developer-only ship commands | apps/desktop/src-tauri/src/commands/uplink/ship.rs:16 |
| [CMT-055](closed/2026-W47.md#cmt-055) | Low | verified | Six public commands and core functions have no comment | apps/desktop/src-tauri/src/commands/app.rs:39 |
| [SEC-100](closed/2026-W47.md#sec-100) | Low | verified | Removing a service leaves its found guides and its Delete account ask in the database | plugins/uplink/backend/src/services/checklist.rs:179 |
| [DEP-017](closed/2026-W47.md#dep-017) | Low | accepted-risk | chrono is unmaintained, through async-imap and rmcp | Cargo.lock:711 |
| [MOD-111](closed/2026-W45.md#mod-111) | Low | verified | models.rs is over 600 lines | crates/core/src/ai/models.rs:25 |
| [SEC-099](closed/2026-W47.md#sec-099) | Low | verified | The manifest's Claude line says what Find sends, not what Check sends | plugins/uplink/manifest.toml:71 |
| [TEST-039](closed/2026-W47.md#test-039) | Low | verified | The rule for which guide opens has no test, and a caller re-tests GM-39.3 with a retyped value | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:27 |
| [CMT-053](closed/2026-W47.md#cmt-053) | Low | verified | Comments that no longer hold, and a shared function with none | plugins/uplink/backend/src/services/guides/flags.rs:19 |
| [MOD-208](closed/2026-W47.md#mod-208) | Info | verified | recheck_found reads every found guide to update one | plugins/uplink/backend/src/services/guides/store.rs:423 |
| [ERR-071](closed/2026-W47.md#err-071) | Medium | verified | Removing an added task leaves its found guide, and a new task can inherit it | plugins/uplink/backend/src/services/guide/tasks.rs:93 |
| [CMT-054](closed/2026-W47.md#cmt-054) | Low | verified | Comments that no longer hold after found guides moved to tab ids | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:52 |
| [UI-015](closed/2026-W47.md#ui-015) | Info | verified | Delete account asked is read from the task list, not from the backend | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:84 |
| [MOD-210](closed/2026-W47.md#mod-210) | Low | verified | The app's today as text is built the same way in two places | plugins/uplink/backend/src/finish/mod.rs:166 |
| [ERR-072](closed/2026-W47.md#err-072) | Low | verified | A mistyped fixed day falls back to the real clock without a word | crates/core/src/lib.rs:84 |
| [NAME-017](closed/2026-W47.md#name-017) | Info | verified | One type has two names in core: AppDay and FixedDay | crates/core/src/lib.rs:88 |
| [TEST-042](closed/2026-W47.md#test-042) | Low | verified | The pacing test sleeps 1.5 s and asserts on wall-clock time | tools/testdata/src/stand_in/claude.rs |
| [MOD-211](closed/2026-W47.md#mod-211) | Low | verified | Cached scenario folders are never deleted | tools/testdata/src/scenario_cache.rs |
| [ERR-073](closed/2026-W47.md#err-073) | Low | verified | Cache check ignores read failures, so it can pass on blind data | tools/testdata/src/scenario_cache.rs |
| [MOD-212](closed/2026-W47.md#mod-212) | Low | verified | Each plugin's testkit.rs is the same 38 lines, copied | plugins/uplink/tools/testdata/src/testkit.rs |
| [MOD-213](closed/2026-W47.md#mod-213) | Info | verified | Small helpers written again across the test-data crates | plugins/uplink/tools/testdata/src/updates/fixtures.rs |
| [MOD-215](closed/2026-W47.md#mod-215) | Low | verified | rust-changed.mjs and rust-tests.mjs import each other | tools/check/rust-tests.mjs:16 |
| [MOD-216](closed/2026-W47.md#mod-216) | Info | verified | Launching a test binary and its label are written in two files | tools/check/test-times.mjs:55 |
| [TEST-043](closed/2026-W47.md#test-043) | Info | verified | lastTimes and the runner's spawn-error path have no test | tools/check/rust-tests.mjs:42 |
| [MOD-217](closed/2026-W47.md#mod-217) | Low | verified | The services folder path is retyped in the ship dialog | plugins/uplink/ui/src/pages/accounts/guide/ship/ShipButton.tsx:41 |
| [MOD-219](closed/2026-W47.md#mod-219) | Low | verified | Three hand-written copies of the link mapping in ship/file.rs | plugins/uplink/backend/src/services/ship/file.rs:92 |
| [MOD-220](closed/2026-W47.md#mod-220) | Info | verified | matches repeats the full GuideBody path | plugins/uplink/backend/src/services/ship/mod.rs:269 |
| [MOD-043](closed/2026-W45.md#mod-043) | Low | superseded | tools/catalog/src has 20 files of three kinds | tools/catalog/src/check.rs:1 |
| [ERR-070](closed/2026-W47.md#err-070) | Low | verified | Guides test data keeps today in a process-wide setting, written outside its lock | tools/testdata/src/uplink/guides_tab.rs:47 |
| [STD-017](closed/2026-W47.md#std-017) | Low | verified | A task name over 80 characters is cut in the request, then fails the reply match, so the paid run is wasted | plugins/uplink/backend/src/services/guides/request.rs:62 |
| [SEC-087](closed/2026-W46.md#sec-087) | Low | verified | A save target's .part opens an existing file or link, skipping the private mode | crates/core/src/plugin_host/files.rs:63 |
| [SEC-088](closed/2026-W46.md#sec-088) | Low | verified | Default save names are built from company names that keep / and .. | plugins/downlink/ui/src/parts/exportRequests.ts:9 |
| [SEC-089](closed/2026-W46.md#sec-089) | Info | verified | The GreenMail test image is pinned by tag, not digest | tools/testdata/src/greenmail.rs:16 |
| [SEC-090](closed/2026-W46.md#sec-090) | Info | verified | The fast Rust test step treats a failed git diff as nothing changed | tools/check/rust-changed.mjs:69 |
| [ARCH-011](closed/2026-W46.md#arch-011) | Medium | verified | The App's launch states install both plugins, yet are listed as "The app, no plugin" | tools/testdata/src/scenarios.rs:44 |
| [ERR-062](closed/2026-W46.md#err-062) | Low | verified | A paused journey whose plugin this build does not ship stops the app from opening | crates/core/src/plugin_host/journey.rs:115 |
| [TEST-034](closed/2026-W46.md#test-034) | Low | verified | The scroll fade's more-below rule has no test | packages/ui-kit/src/hooks/useScrollFade.ts:15 |
| [CMT-047](closed/2026-W46.md#cmt-047) | Info | verified | project-structure.md lists only one ui-kit hook | docs/app/project-structure.md:150 |
| [CMT-046](closed/2026-W46.md#cmt-046) | Low | verified | A comment left on the wrong function, and functions with no comment | plugins/downlink/backend/src/requests/view.rs:335 |
| [MOD-184](closed/2026-W46.md#mod-184) | Low | verified | Check again skips the one-open-request-per-kind rule | plugins/downlink/backend/src/requests/follow.rs:341 |
| [CMT-048](closed/2026-W46.md#cmt-048) | Low | verified | scrub_key's comment took service_problem's line, which now has none | crates/core/src/ai/cloud.rs:86 |
| [TEST-035](closed/2026-W46.md#test-035) | Info | verified | scrub_key's test is a second test module with a duplicate case | crates/core/src/ai/cloud.rs:353 |
| [MOD-187](closed/2026-W46.md#mod-187) | Info | verified | Memory and disk are read again on every model_status poll | crates/core/src/ai/models.rs:305 |
| [MOD-188](closed/2026-W46.md#mod-188) | Low | verified | The backup passphrase rule is written in Rust and again in TypeScript | apps/desktop/src/parts/passphrase.ts:10 |
| [MOD-189](closed/2026-W46.md#mod-189) | Low | verified | take_restored reads plugin_secret outside the secrets module, and mixes four jobs | crates/core/src/data_folder/backup.rs:146 |
| [CMT-049](closed/2026-W46.md#cmt-049) | Info | verified | medium in the App test data has no comment | tools/testdata/src/app/models.rs:121 |
| [MOD-191](closed/2026-W47.md#mod-191) | Low | verified | Stripping rule IDs left a broken comment and empty assert tails | tools/testdata/src/downlink/manifest.rs:3 |
| [SEC-093](closed/2026-W47.md#sec-093) | Medium | verified | Chat on a rewriting topic sends the letter's details unmasked | crates/core/src/ai/chat.rs:438 |
| [ERR-065](closed/2026-W47.md#err-065) | Low | verified | send_chat checks the assistant is on before the lock that marks the reply | crates/core/src/ai/chat.rs:432 |
| [CMT-051](closed/2026-W47.md#cmt-051) | Info | verified | Two crate-visible functions have no comment | crates/core/src/ai/types.rs:33 |
| [NAME-015](closed/2026-W47.md#name-015) | Low | verified | Stale dataset IDs left in names and prose after the dataset merge | tools/testdata/src/downlink/optional_ai/mod.rs:99 |
| [SEC-094](closed/2026-W47.md#sec-094) | Medium | verified | An empty fetch-domain list lets Claude read any page | crates/core/src/ai/claude/messages.rs:31 |
| [SEC-095](closed/2026-W47.md#sec-095) | Medium | verified | A paused task may reset its search and fetch caps each round | crates/core/src/ai/claude/task.rs |
| [SEC-096](closed/2026-W47.md#sec-096) | Info | verified | gitleaks flags the stand-in's synthetic test key header | tools/testdata/src/stand_in/claude.rs:83 |
| [MOD-192](closed/2026-W47.md#mod-192) | Low | verified | ModelRequest::stream dispatches Claude by an early return and an unreachable arm | crates/core/src/ai/chat.rs:236 |
| [MOD-193](closed/2026-W47.md#mod-193) | Low | verified | Claude's chat reader repeats chat.rs's stream reader with different limits | crates/core/src/ai/claude/chat.rs:59 |
| [ARCH-012](closed/2026-W47.md#arch-012) | Low | verified | ai::chat and ai::claude import each other, and chat holds the web-task type to count spend | crates/core/src/ai/types.rs:174 |
| [TEST-038](closed/2026-W47.md#test-038) | Low | verified | Claude chat's reply cap and streamed error event have no test | crates/core/src/ai/claude/chat.rs:95 |
| [ERR-067](closed/2026-W47.md#err-067) | Low | verified | A task's yes is spent before the key and running-place checks | crates/core/src/ai/claude/task.rs:146 |
| [CMT-052](closed/2026-W47.md#cmt-052) | Info | verified | Public functions in changed files have no comment | plugins/uplink/backend/src/services/catalog/types.rs:46 |
| [MOD-197](closed/2026-W47.md#mod-197) | Low | verified | The replace-your-guide flow for a found guide is written twice | plugins/uplink/ui/src/pages/accounts/guide/FoundGuide.tsx:84 |
| [MOD-198](closed/2026-W47.md#mod-198) | Info | verified | The plural helper is written three times in the Guides UI | plugins/uplink/ui/src/pages/accounts/guides/guidesText.ts:37 |
| [MOD-199](closed/2026-W47.md#mod-199) | Low | verified | guides::run::send_all is 109 lines | plugins/uplink/backend/src/services/guides/run.rs:143 |
| [MOD-195](closed/2026-W47.md#mod-195) | Low | verified | guides::run::run is 157 lines and writes the left-out update twice | plugins/uplink/backend/src/services/guides/run.rs:79 |
| [SEC-097](closed/2026-W47.md#sec-097) | Medium | verified | A failed Claude task's cost never reaches the run, so the cap undercounts it | plugins/uplink/backend/src/services/guides/run.rs:189 |
| [ERR-066](closed/2026-W47.md#err-066) | Low | verified | The Guides view can mark a just-started run stopped, and two Fetches can race | apps/desktop/src-tauri/src/commands/uplink/guides.rs:16 |
| [MOD-196](closed/2026-W47.md#mod-196) | Info | verified | The Guides module builds today's date in two places | plugins/uplink/backend/src/services/guides/view.rs:130 |
| [TEST-037](closed/2026-W47.md#test-037) | Info | rejected | Merged datasets' marker blocks are hand-kept and unchecked | tools/testdata/src/downlink/optional_ai/mod.rs:23 |
| [TEST-036](closed/2026-W47.md#test-036) | Low | rejected | The ERR-065 turn-off guard in send_chat has no test | crates/core/src/ai/chat.rs:434 |
| [ERR-064](closed/2026-W47.md#err-064) | Low | verified | A request can take a turn already raised by turning the assistant off | crates/core/src/ai/chat.rs:516 |
| [TEST-033](closed/2026-W46.md#test-033) | Low | verified | EventKind's stored names are listed twice with no round-trip test; a missed kind vanishes | plugins/downlink/backend/src/requests/progress.rs:41 |
| [CMT-050](closed/2026-W47.md#cmt-050) | Info | verified | Two Downlink AI states now shared with the plugin tests have no comment | tools/testdata/src/downlink/optional_ai/states.rs:131 |
| [SEC-092](closed/2026-W47.md#sec-092) | Low | verified | A topic's masks are made at its first question and never re-read | crates/core/src/ai/chat.rs:478 |
| [SEC-091](closed/2026-W47.md#sec-091) | Medium | verified | Masking matches the exact text only, so other spellings of a detail reach the model | crates/core/src/ai/mask.rs:120 |
| [ERR-063](closed/2026-W47.md#err-063) | Low | verified | The draft's masks and sent text live beside the draft and are reset in four places | crates/core/src/ai/types.rs:95 |
| [SEC-086](closed/2026-W46.md#sec-086) | Medium | verified | Reword sends the user's name, account, and reference to the model | plugins/downlink/backend/src/assistant.rs:63 |
| [STD-016](closed/2026-W46.md#std-016) | Low | verified | Changing one tool-use line asks every saved tool server twice | crates/core/src/ai/tool_uses.rs:275 |
| [ARCH-010](closed/2026-W46.md#arch-010) | Medium | verified | Shell scenarios are built on Uplink, yet listed as "The app, no plugin" | tools/testdata/src/scenarios.rs:49 |
| [MOD-164](closed/2026-W46.md#mod-164) | Low | verified | Archive-and-manifest writing is written five times in Uplink's test data | tools/testdata/src/uplink/mod.rs:293 |
| [MOD-165](closed/2026-W46.md#mod-165) | Low | verified | The Overview words a moved item's status in its own copy of the Move page's logic | plugins/uplink/ui/src/pages/overview/overviewParts.ts:177 |
| [MOD-167](closed/2026-W46.md#mod-167) | Low | verified | Core waits for a job to stop in three different loops | crates/core/src/jobs/control.rs:136 |
| [CMT-041](closed/2026-W46.md#cmt-041) | Low | verified | GENERATOR_UPDATED's comment is a 25-line chunk history | tools/testdata/src/uplink/mod.rs:11 |
| [MOD-168](closed/2026-W46.md#mod-168) | Low | verified | overallStatus is used only by its test | plugins/uplink/ui/src/pages/overview/overviewParts.ts:32 |
| [NAME-010](closed/2026-W45.md#name-010) | Info | verified | The Uplink plugin id is held in a variable named gmail | tools/testdata/src/uplink/takeout.rs:58 |
| [MOD-170](closed/2026-W46.md#mod-170) | Low | verified | The moved-from state is an empty string for "was kept by hand" | plugins/downlink/backend/src/requests/mod.rs:124 |
| [MOD-171](closed/2026-W46.md#mod-171) | Low | verified | Plain::parse repeats the rights-order check from Laws::parse | plugins/downlink/backend/src/laws.rs:287 |
| [MOD-059](closed/2026-W45.md#mod-059) | Low | verified | requests/mod.rs is 783 lines, with types, storage, views, and the save file | plugins/downlink/backend/src/requests/mod.rs:1 |
| [MOD-070](closed/2026-W45.md#mod-070) | Low | verified | view::request and mark are over the function limit | plugins/downlink/backend/src/requests/view.rs:343 |
| [MOD-175](closed/2026-W46.md#mod-175) | Info | verified | SOON_SHOWN is exported but used only in its own file | plugins/downlink/ui/src/pages/overview/overviewParts.ts:70 |
| [CMT-042](closed/2026-W46.md#cmt-042) | Info | verified | The focusVisible cast in Select.close has no comment | packages/ui-kit/src/controls/Select/Select.tsx:78 |
| [MOD-176](closed/2026-W46.md#mod-176) | Low | verified | The message-refused rule is written in Rust and again in TypeScript, and the UI never reads the backend's | plugins/uplink/backend/src/tell.rs:115 |
| [MOD-177](closed/2026-W46.md#mod-177) | Low | verified | tell.rs is 617 lines before its tests | plugins/uplink/backend/src/tell/mod.rs:1 |
| [MOD-178](closed/2026-W46.md#mod-178) | Low | verified | moving/view.rs state grew to 110 lines with the re-pick block inline | plugins/uplink/backend/src/moving/view.rs:68 |
| [CMT-043](closed/2026-W46.md#cmt-043) | Low | verified | Public functions with no comment above them | plugins/uplink/backend/src/imap.rs:369 |
| [MOD-172](closed/2026-W46.md#mod-172) | Low | verified | ConnectForm is a 122-line component that writes the same field three times | plugins/uplink/ui/src/parts/ConnectForm.tsx:15 |
| [MOD-182](closed/2026-W46.md#mod-182) | Low | verified | Two queries decide the same launch journey | crates/core/src/plugin_host/journey.rs:75 |
| [CMT-044](closed/2026-W46.md#cmt-044) | Info | verified | Two public scenario `all` functions have no comment | tools/testdata/src/scenarios.rs:50 |
| [CMT-045](closed/2026-W46.md#cmt-045) | Info | verified | seed_uplink's comment says it installs nothing it does | tools/testdata/src/app/states.rs:87 |
| [MOD-183](closed/2026-W46.md#mod-183) | Info | verified | Resume resolves a plugin's name in two places | apps/desktop/src/routes/resume/Resume.tsx:44 |
| [TEST-032](closed/2026-W46.md#test-032) | Info | verified | The unchecked-Move warning has no test on its true branch | tools/testdata/src/uplink/plugin_tests/finish.rs:348 |
| [MOD-181](closed/2026-W46.md#mod-181) | Info | verified | Migration 0022's second statement is indented | plugins/uplink/backend/migrations/0022-unsubscribe-instant.sql:2 |
| [MOD-180](closed/2026-W46.md#mod-180) | Low | verified | Finish's view builds the whole Move state to read one flag | plugins/uplink/backend/src/finish/mod.rs:59 |
| [TEST-031](closed/2026-W46.md#test-031) | Info | rejected | A scan-class test restates the spec's values in the test | plugins/uplink/backend/src/services/scan/organizations/tests.rs:89 |
| [MOD-166](closed/2026-W46.md#mod-166) | Low | verified | Downlink's export helper sits in the Requests page folder while a shared part imports it | plugins/downlink/ui/src/parts/RemoveDialog.tsx:6 |
| [MOD-169](closed/2026-W46.md#mod-169) | Info | verified | The file name of a picked path is worked out twice | apps/desktop/src/parts/DataDialogs.tsx:144 |
| [ERR-060](closed/2026-W46.md#err-060) | Low | verified | The app database lock is held across a folder listing when a picked file is read or noted | crates/core/src/plugin_host/files.rs:31 |
| [ERR-061](closed/2026-W46.md#err-061) | Low | verified | FileSecrets reads without the lock its writes take | crates/core/src/app/secrets.rs:146 |
| [SEC-085](closed/2026-W46.md#sec-085) | Info | verified | gitleaks reports the synthetic stand-in passwords in eight records, with no allowlist | tools/testdata/src/stand_in/mailbox/tests.rs:151 |
| [MOD-098](closed/2026-W45.md#mod-098) | Medium | verified | Text buttons are drawn in nine page stylesheets beside the ui-kit's text Button | plugins/uplink/ui/src/pages/accounts/Checklist.module.css:192 |
| [CMT-036](closed/2026-W46.md#cmt-036) | Low | verified | project-structure.md lists tools/ai and tools/git, which are gone | docs/app/project-structure.md:50 |
| [CMT-027](closed/2026-W46.md#cmt-027) | Low | verified | Both e2e-tester agents point at the deleted app-testing skill | .claude/agents/e2e-tester.md:24, .opencode/agents/e2e-tester.md:48 |
| [MOD-132](closed/2026-W46.md#mod-132) | Info | verified | release.commands repeat the paths the pnpm release scripts hold | .workflow/config.json:217-220, package.json:29-30 |
| [MOD-123](closed/2026-W45.md#mod-123) | Info | verified | Freeorbit's config lists the deleted code-reviewer agent as a loose doc | .workflow/config.json:29 |
| [MOD-112](closed/2026-W45.md#mod-112) | Low | verified | stand_in.rs is 630 lines above its tests, and the scanner does not list tools/ | tools/testdata/src/stand_in.rs:1 |
| [MOD-117](closed/2026-W45.md#mod-117) | Low | verified | stand_in.rs repeats its own file names and its CLI check | tools/testdata/src/stand_in.rs:75 |
| [MOD-118](closed/2026-W45.md#mod-118) | Low | verified | The scenario test helper is copied into eight test modules | tools/testdata/src/scenarios.rs:158 |
| [MOD-163](closed/2026-W46.md#mod-163) | Low | verified | A narrow-width rule in Requests.module.css can never match | plugins/downlink/ui/src/pages/requests/send/Send.module.css:21 |
| [MOD-150](closed/2026-W46.md#mod-150) | Low | verified | lib.rs still holds the picked-file, hidden-help, and job methods | crates/core/src/jobs/control.rs:13 |
| [TEST-029](closed/2026-W46.md#test-029) | Medium | verified | The screen review's overview entry still points at the old flat path | tools/design/screen-scope.mjs:164 |
| [MOD-152](closed/2026-W46.md#mod-152) | Low | verified | Dead classes in five page stylesheets | plugins/uplink/ui/src/pages/move/MoveSteps.module.css:228 |
| [MOD-151](closed/2026-W46.md#mod-151) | Low | verified | Pieces several pages share sit in one page's folder | apps/desktop/src/shell/Shell.tsx:9 |
| [CMT-037](closed/2026-W46.md#cmt-037) | Low | verified | Two public constructors and a public method in core have no comment | crates/core/src/app/secrets.rs:107 |
| [ERR-057](closed/2026-W46.md#err-057) | Low | verified | Reading a picked file's siblings can show raw OS error text | crates/core/src/plugin_host/files.rs:322 |
| [ERR-056](closed/2026-W46.md#err-056) | Info | verified | check_migration_order is public and returns a bare String | crates/build-lists/src/lib.rs:42 |
| [CMT-035](closed/2026-W46.md#cmt-035) | Low | verified | Three public constructors and one id have no comment | plugins/uplink/backend/src/mail/mbox/mod.rs:33 |
| [SEC-018](closed/2026-W45.md#sec-018) | Low | verified | A tool server's JSON reply has no size limit | `tool_server.rs:126` |
| [DEP-016](closed/2026-W46.md#dep-016) | Low | verified | rmcp 3.8.0 buffers an unbounded JSON reply (RUSTSEC-2026-0462); 3.9.0 fixes it | Cargo.toml:60, crates/core/src/ai/tool_server.rs:29 |
| [DEP-015](closed/2026-W46.md#dep-015) | Low | verified | libsqlite3-sys 0.38.2 bundles SQLite before 3.54.0 (RUSTSEC-2026-0459) | Cargo.toml:42, crates/core/src/data_folder/copy.rs:28 |
| [MOD-145](closed/2026-W46.md#mod-145) | Low | rejected | An area id that prefixes another could mix their frames | kit lib/design/docchecks.mjs |
| [STD-013](closed/2026-W46.md#std-013) | Info | rejected | The question-pictures port is fixed at 8765 with no conflict handling | kit lib/design/view.mjs |
| [DEP-014](closed/2026-W46.md#dep-014) | Info | rejected | workflow-init runs the kit from a tag, which can move | kit plugins/core/skills/workflow-init/SKILL.md |
| [MOD-140](closed/2026-W46.md#mod-140) | Medium | rejected | The kit's AGENTS.md data slot has no closing marker | kit docs/root/AGENTS.md |
| [DEP-013](closed/2026-W46.md#dep-013) | Medium | rejected | Freeorbit still pinned kit v0.19.0 while its scripts call v0.20.0's commands | package.json |
| [ERR-031](closed/2026-W46.md#err-031) | Low | rejected | The threat-model check reads Done as stepWords[0] | kit lib/docs/check.mjs checkThreatModel |
| [MOD-127](closed/2026-W46.md#mod-127) | Low | verified | Freeorbit's config lists the moved design-test-data skill as a loose doc | .workflow/config.json:31 |
| [MOD-130](closed/2026-W46.md#mod-130) | Low | verified | docs.loose still lists the deleted app-testing SKILL.md | .workflow/config.json:29 |
| [STD-012](closed/2026-W46.md#std-012) | Info | accepted-risk | No boundary row for the test driver's inspector and /tmp state | kit lib/app/driver.mjs:35,52,91,232-235,540; docs/app/threat-model.md:24,45 |
| [SEC-061](closed/2026-W45.md#sec-061) | Low | accepted-risk | The release job installs the kit it never uses, and keeps the deploy key through signing | .github/workflows/release.yml:54 |
| [SEC-062](closed/2026-W45.md#sec-062) | Info | accepted-risk | The Claude plugin pin is a tag, while the lockfile pins a commit | .claude/settings.json:10 |
| [MOD-097](closed/2026-W45.md#mod-097) | Low | verified | The controls check can no longer see a framed control | tools/design/controls.mjs:78 |
| [MOD-109](closed/2026-W45.md#mod-109) | Info | verified | Copy to the clipboard is written twice | plugins/downlink/ui/src/pages/requests/copy.ts:5 |
| [NAME-009](closed/2026-W45.md#name-009) | Info | verified | GmailServiceAdded names an Uplink checklist result after Gmail | apps/desktop/src-tauri/src/commands/uplink/accounts.rs:98 |
| [CMT-023](closed/2026-W45.md#cmt-023) | Low | verified | Two comments sit on the wrong piece | plugins/uplink/ui/src/pages/move/moveNotes.ts:78 |
| [TEST-009](closed/2026-W45.md#test-009) | Low | verified | Two Downlink UI rules have no test | plugins/downlink/ui/src/pages/requests/RequestPanel.tsx:48 |
| [UI-012](closed/2026-W45.md#ui-012) | Low | verified | The Catalog's Coming later rows name no chunk | apps/desktop/src/routes/Catalog.tsx:15 |
| [MOD-099](closed/2026-W45.md#mod-099) | Medium | verified | The progress bar is drawn five ways, with no ui-kit piece | apps/desktop/src/shell/Shell.module.css:181 |
| [MOD-100](closed/2026-W45.md#mod-100) | Medium | verified | Requests draws its own list rows and group heads | plugins/downlink/ui/src/pages/requests/Requests.tsx:106 |
| [SEC-059](closed/2026-W45.md#sec-059) | Info | verified | The debug bindings export drafts in the shared temp folder under a guessable name | apps/desktop/src-tauri/src/lib.rs:205 |
| [MOD-104](closed/2026-W45.md#mod-104) | Low | verified | Requests is 150 lines and RequestPanel 140 | plugins/downlink/ui/src/pages/requests/RequestPanel.tsx:93 |
| [MOD-103](closed/2026-W45.md#mod-103) | Low | verified | Checklist is 158 lines | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:14 |
| [MOD-102](closed/2026-W45.md#mod-102) | Low | verified | Catalog is 174 lines, and five handlers repeat one shape | apps/desktop/src/routes/Catalog.tsx:34 |
| [MOD-101](closed/2026-W45.md#mod-101) | Low | verified | LetterStep is 188 lines and holds the letter-keeping logic | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:25 |
| [MOD-108](closed/2026-W45.md#mod-108) | Low | verified | Uplink accounts/ has 14 code files in two groups | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:1 |
| [MOD-107](closed/2026-W45.md#mod-107) | Low | verified | The letter step's files sit loose in requests/ | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:1 |
| [MOD-106](closed/2026-W45.md#mod-106) | Low | verified | Requests.module.css is 696 lines for 21 components in four folders | plugins/downlink/ui/src/pages/requests/Requests.module.css:1 |
| [MOD-105](closed/2026-W45.md#mod-105) | Low | verified | moving::view::state is 132 lines and queries Takeout's table itself | plugins/uplink/backend/src/moving/view.rs:41 |
| [SEC-058](closed/2026-W45.md#sec-058) | Info | verified | The model and runner download follows redirects to any https host | crates/core/src/ai/fetch.rs:36 |
| [SEC-057](closed/2026-W45.md#sec-057) | Low | verified | Uninstall with delete and Delete data go ahead while a job is still running | crates/core/src/lib.rs:482 |
| [NAME-008](closed/2026-W45.md#name-008) | Low | verified | Task has no line in the word list | docs/app/project-structure.md:228 |
| [MOD-060](closed/2026-W45.md#mod-060) | Low | verified | The UI works out a request's status rules again, and picks the last answer in a different order from Rust | plugins/downlink/ui/src/pages/requests/DueBox.tsx:59 |
| [MOD-071](closed/2026-W45.md#mod-071) | Low | verified | FollowStep holds two screens, and RequestPanel holds the path | plugins/downlink/ui/src/pages/requests/follow/FollowStep.tsx:35 |
| [MOD-081](closed/2026-W45.md#mod-081) | Low | verified | Date and list wording helpers are rewritten per package | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:31 |
| [MOD-093](closed/2026-W45.md#mod-093) | Low | verified | The five status names are written three times | plugins/uplink/ui/src/pages/accounts/Checklist.tsx:13 |
| [MOD-091](closed/2026-W45.md#mod-091) | Low | verified | Org is built field by field in four places | plugins/uplink/backend/src/services/scan.rs:319 |
| [MOD-092](closed/2026-W45.md#mod-092) | Low | verified | The guide reads the scan's table and repeats its link-and-date pairing | plugins/uplink/backend/src/services/guide/mod.rs:131 |
| [CMT-021](closed/2026-W45.md#cmt-021) | Low | verified | PERSONAL's comment sits on MAX_NAME | plugins/uplink/backend/src/services/scan/organizations.rs:14 |
| [CMT-022](closed/2026-W45.md#cmt-022) | Low | verified | The hand-over dialog says only to and kind come from the page, but it also uses from | apps/desktop/src/shell/HandoverDialog.tsx:23 |
| [MOD-090](closed/2026-W45.md#mod-090) | Low | verified | HandoverRequest.toName is set by the page and never read | packages/plugin-client/src/handover.ts:13 |
| [ERR-021](closed/2026-W45.md#err-021) | Low | verified | Switching plugin resets panel and chat but not draft or question | apps/desktop/src/shell/AssistantPanel.tsx:142 |
| [ERR-022](closed/2026-W45.md#err-022) | Low | verified | A failed Clear or Add a task hides every tab's guide until the user leaves | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:181 |
| [UI-011](closed/2026-W45.md#ui-011) | Low | verified | The Unsubscribe tab calls a mail the newest when an older one gave the link | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:57 |
| [TEST-008](closed/2026-W45.md#test-008) | Low | verified | The unsubscribe link's length limit and its tab rules have no test | plugins/uplink/backend/src/mail/headers.rs:24 |
| [MOD-095](closed/2026-W45.md#mod-095) | Low | verified | AssistantPanel is 156 lines with three pollers | apps/desktop/src/shell/AssistantPanel.tsx:127 |
| [MOD-094](closed/2026-W45.md#mod-094) | Low | verified | GuideEditor grew to 204 lines | plugins/uplink/ui/src/pages/accounts/GuideEditor.tsx:96 |
| [MOD-096](closed/2026-W45.md#mod-096) | Low | verified | SectionEditor runs three parts in one 186-line component | plugins/uplink/ui/src/pages/accounts/GuideEditor.tsx:335 |
| [MOD-044](closed/2026-W45.md#mod-044) | Low | verified | The catalog TUI's app.rs is 898 lines and holds four jobs | tools/catalog/src/tui/app.rs:1 |
| [SEC-056](closed/2026-W45.md#sec-056) | Low | verified | A mailto's local part may carry percent-encoded extra recipients | plugins/uplink/backend/src/mail/headers.rs:92 |
| [SEC-055](closed/2026-W45.md#sec-055) | Medium | verified | A backslash in an unsubscribe link's host passes the own-site check | plugins/uplink/backend/src/mail/headers.rs:66 |
| [SEC-054](closed/2026-W45.md#sec-054) | Low | verified | A failed read of lines_recorded lets a plugin turn on without its new lines | crates/core/src/updates.rs:82 |
| [SEC-053](closed/2026-W45.md#sec-053) | Low | verified | A header's mailto link opens with the query the sender wrote | plugins/uplink/backend/src/mail/headers.rs:57 |
| [SEC-052](closed/2026-W45.md#sec-052) | Medium | verified | A stranger's List-Unsubscribe link is offered as the service's own | plugins/uplink/backend/src/mail/headers.rs:45 |
| [MOD-078](closed/2026-W45.md#mod-078) | Low | verified | Downlink accepts a hand-over only from Uplink, while its manifest and core offer it to any sender | plugins/downlink/backend/src/companies/handover.rs:25 |
| [MOD-079](closed/2026-W45.md#mod-079) | Low | verified | handover_targets offers a target that handover_offer then refuses | crates/core/src/handover.rs:91 |
| [ERR-016](closed/2026-W45.md#err-016) | Low | verified | The hand-over dialog mixes the page's request with an offer that may be stale | apps/desktop/src/shell/HandoverDialog.tsx:45 |
| [UI-010](closed/2026-W45.md#ui-010) | Low | verified | The hand-over dialog shows no loading state | apps/desktop/src/shell/HandoverDialog.tsx:102 |
| [MOD-080](closed/2026-W45.md#mod-080) | Low | verified | The shell copies Downlink's tested today() without its test | apps/desktop/src/shell/HandoverDialog.tsx:19 |
| [MOD-082](closed/2026-W45.md#mod-082) | Low | verified | Whether an Uplink company can be edited is decided in SQL and again in the UI | plugins/downlink/backend/src/companies/mine.rs:219 |
| [MOD-083](closed/2026-W45.md#mod-083) | Low | verified | The already-on-the-list sets are built twice in Downlink | plugins/downlink/backend/src/companies/handover.rs:85 |
| [MOD-084](closed/2026-W45.md#mod-084) | Low | verified | Companies and Accounts grew past 100 lines with the hand-over | plugins/downlink/ui/src/pages/prepare/Companies.tsx:24 |
| [NAME-007](closed/2026-W45.md#name-007) | Low | verified | sends means two things in the manifest | crates/plugin-api/src/manifest.rs:39 |
| [MOD-085](closed/2026-W45.md#mod-085) | Low | verified | LetterStep holds the reword flow beside the letter form | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:35 |
| [CMT-020](closed/2026-W45.md#cmt-020) | Low | verified | `requests::view::request` has no comment | plugins/downlink/backend/src/requests/view.rs:479 |
| [ERR-017](closed/2026-W45.md#err-017) | Low | verified | The assistant reads every `PluginError::Other` from `request()` as gone | plugins/downlink/backend/src/assistant.rs:94 |
| [MOD-086](closed/2026-W45.md#mod-086) | Low | verified | The row's suggested task and the tab a service opens on come from two category rules | plugins/uplink/backend/src/services/guide.rs:659 |
| [MOD-087](closed/2026-W45.md#mod-087) | Low | verified | guide.rs holds six jobs in 718 lines | plugins/uplink/backend/src/services/guide.rs:1 |
| [ERR-018](closed/2026-W45.md#err-018) | Low | verified | The guide loads twice, and a late answer can blank the open service | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:138 |
| [ERR-019](closed/2026-W45.md#err-019) | Low | verified | A refused task rename looks like success, and a failed save leaves the rename done | plugins/uplink/ui/src/pages/accounts/GuideEditor.tsx:166 |
| [ERR-020](closed/2026-W45.md#err-020) | Info | verified | Every tab mounts its own Find and Check, so leaving a service clears the topic once per tab | plugins/uplink/ui/src/pages/accounts/ServiceGuide.tsx:335 |
| [MOD-089](closed/2026-W45.md#mod-089) | Info | verified | The task names are copied into the checklist tag | plugins/uplink/ui/src/pages/accounts/suggestedTag.ts:3 |
| [SEC-051](closed/2026-W45.md#sec-051) | Low | verified | A plugin update that adds sends or receives is never shown to an existing install | crates/core/src/updates.rs:15 |
| [SEC-050](closed/2026-W45.md#sec-050) | Low | verified | The hand-over dialog names the receiver from the page's event, not from core | apps/desktop/src/shell/HandoverDialog.tsx:80 |
| [SEC-049](closed/2026-W45.md#sec-049) | Low | verified | Send re-reads the items, so the copy can hold fields the user never saw | crates/core/src/handover.rs:143 |
| [MOD-088](closed/2026-W45.md#mod-088) | Info | rejected | Every guide command has a one-line twin that only passes the shipped catalog | plugins/uplink/backend/src/services/guide.rs:176 |
| [STD-011](closed/2026-W45.md#std-011) | Low | verified | SEC-PROMPT does not say a prompt never holds a secret | docs/workflow/code-standards.md:71 |
| [STD-010](closed/2026-W45.md#std-010) | Low | verified | No rule covers how the webview shows untrusted text or where it can go | docs/workflow/code-standards.md:74 |
| [STD-009](closed/2026-W45.md#std-009) | Low | verified | No rule asks that a check which fails refuses | docs/workflow/code-standards.md:74 |
| [STD-008](closed/2026-W45.md#std-008) | Low | verified | No rule asks that a model or cloud service gets the least data a task needs | docs/workflow/code-standards.md:77 |
| [DEP-012](closed/2026-W45.md#dep-012) | Low | accepted-risk | pin-utils is unmaintained, through async-imap | RUSTSEC-2026-0441 |
| [MOD-065](closed/2026-W45.md#mod-065) | Low | verified | requests/ has 18 code files, and the Wait pieces form a group | plugins/downlink/ui/src/pages/requests |
| [UI-009](closed/2026-W45.md#ui-009) | Medium | verified | An answer marked on a request kept by hand always reads "Answered in part" | plugins/downlink/backend/src/requests/view.rs:229 |
| [MOD-069](closed/2026-W45.md#mod-069) | Low | verified | The list and overview work out the reminder and complaint rules again, and disagree with Rust | plugins/downlink/ui/src/pages/requests/follow/followLines.ts:17 |
| [ERR-013](closed/2026-W45.md#err-013) | Low | verified | The close dialog's default check has no error path, and its label repeats the six months | plugins/downlink/ui/src/pages/requests/follow/CloseDialog.tsx:36 |
| [TEST-007](closed/2026-W45.md#test-007) | Low | verified | Where a sent request opens, and the path's statuses, have no test | plugins/downlink/ui/src/pages/requests/RequestPanel.tsx:28 |
| [CMT-017](closed/2026-W45.md#cmt-017) | Low | verified | Store helpers and the downlink Overview lack their comment | plugins/downlink/backend/src/requests/store.rs:32 |
| [ERR-015](closed/2026-W45.md#err-015) | Medium | verified | A failed letter save is marked as kept, so the next Back or Next skips the retry | plugins/downlink/ui/src/pages/requests/LetterStep.tsx:43 |
| [MOD-076](closed/2026-W45.md#mod-076) | Low | verified | The regulator's reference line is built by replacing "with you" in a law-file string | plugins/downlink/backend/src/requests/follow.rs:392 |
| [MOD-077](closed/2026-W45.md#mod-077) | Info | verified | owes_answer and days_late now decide "owes an answer" in two places | plugins/downlink/backend/src/requests/progress.rs:266 |
| [CMT-019](closed/2026-W45.md#cmt-019) | Info | verified | removeLines has no comment | plugins/downlink/ui/src/pages/records/removeLines.ts:18 |
| [MOD-075](closed/2026-W45.md#mod-075) | Low | verified | follow.rs is over the 600-line limit and holds both the follow-up letters and the close writes | plugins/downlink/backend/src/requests/follow.rs |
| [ARCH-009](closed/2026-W45.md#arch-009) | Info | rejected | Target lives in export.rs though removal also uses it | plugins/downlink/backend/src/export.rs:26 |
| [E2E-018](#e2e-018) | Low | verified | Nothing is ticked on Ask, though the frame ticks A copy | dr-requests-ask |
| [E2E-017](#e2e-017) | Low | verified | A company already on the list cannot be opened from the search | dr-prepare-companies |
| [E2E-016](#e2e-016) | Low | verified | A 500-character name runs under Edit and Remove, and the Saved line runs past the card | dr-prepare-companies-list |
| [E2E-015](#e2e-015) | Low | verified | A quoted local-part email is refused | dr-prepare-add |
| [E2E-014](#e2e-014) | Low | verified | An http:// form address is accepted though the message says a web address starts with https:// | dr-prepare-add |
| [E2E-011](#e2e-011) | Low | verified | No way to record a second ID request while paused | dr-requests-id |
| [E2E-010](#e2e-010) | Low | verified | The letter does not carry today's date | dr-requests-letter |
| [E2E-009](#e2e-009) | Low | verified | The complaint leaves out the refusal reason, and says "you hold" to the regulator | dr-requests-complaint |
| [E2E-008](#e2e-008) | Low | verified | The reminder has no date when marked sent, and its letter omits the due date | dr-requests-reminder |
| [E2E-007](#e2e-007) | Medium | verified | A noted reference is not carried into the reminder | dr-requests-reminder |
| [E2E-006](#e2e-006) | Medium | verified | The too-far reply is dated today with no date field, and can be marked twice | dr-requests-id-reply |
| [E2E-005](#e2e-005) | Medium | verified | A proof date before the ID request is accepted, and the request stays paused | dr-requests-id |
| [E2E-004](#e2e-004) | Medium | verified | A late request answered in part is not counted or listed as late | Overview and Requests header |
| [E2E-001](#e2e-001) | Low | verified | Export gives no sign that the file was saved | dr-requests-ask, Export |
| [MOD-072](closed/2026-W45.md#mod-072) | Low | verified | follow.rs repeats the event insert and the name fallback | plugins/downlink/backend/src/requests/follow.rs:444 |
| [ERR-012](closed/2026-W45.md#err-012) | Low | verified | Close and Check again write in several steps, not one | plugins/downlink/backend/src/requests/follow.rs:487 |
| [CMT-018](closed/2026-W45.md#cmt-018) | Info | verified | A test-data stub names chunk 28, which is done | tools/testdata/src/downlink/mod.rs:34 |
| [MOD-073](closed/2026-W45.md#mod-073) | Low | verified | csv_cell is copied from Uplink, and the copies already differ | plugins/downlink/backend/src/export.rs:207 |
| [ERR-014](closed/2026-W45.md#err-014) | Low | verified | RemoveDialog shows no way out when the removal lookup fails | plugins/downlink/ui/src/pages/records/RemoveDialog.tsx:25 |
| [E2E-002](#e2e-002) | Info | rejected | One request is exported only from the remove dialog | dr-requests-ask |
| [MOD-074](closed/2026-W45.md#mod-074) | Info | rejected | export() reads each request again after listing them | plugins/downlink/backend/src/export.rs:52 |
| [SEC-048](closed/2026-W45.md#sec-048) | Low | verified | downlink_default_check skips the plugin's context check | apps/desktop/src-tauri/src/commands/downlink/requests.rs:249 |
| [SEC-047](closed/2026-W45.md#sec-047) | Low | verified | Nothing checks that a shipped company's request form is https | plugins/downlink/tools/companies/src/lib.rs:55 |
| [CMT-015](closed/2026-W45.md#cmt-015) | Low | verified | Two comments say the opener allows only http and https, but it now allows mailto | apps/desktop/src-tauri/capabilities/default.json:4 |
| [MOD-061](closed/2026-W45.md#mod-061) | Low | verified | The overview and the Requests list group and label rows separately, and small helpers are copied | plugins/downlink/ui/src/pages/overviewParts.ts:30 |
| [MOD-062](closed/2026-W45.md#mod-062) | Low | verified | Open <company> on the overview opens the Requests page on its first row, not that company | plugins/downlink/ui/src/pages/overviewParts.ts:21 |
| [UI-008](closed/2026-W45.md#ui-008) | Low | verified | Letter ready in the list does not match the panel's check for a request kept by hand | plugins/downlink/backend/src/requests/view.rs:242 |
| [MOD-063](closed/2026-W45.md#mod-063) | Low | verified | The deadline rule is written into the Wait screens while the law files hold it | plugins/downlink/ui/src/pages/requests/WaitStep.tsx:86 |
| [TEST-006](closed/2026-W45.md#test-006) | Low | verified | Wait-step decisions in the UI have no test | plugins/downlink/ui/src/pages/requests/DueBox.tsx:12 |
| [ERR-010](closed/2026-W45.md#err-010) | Low | verified | Ask drops a failed choices load and shows Loading for good | plugins/downlink/ui/src/pages/requests/AskStep.tsx:36 |
| [MOD-064](closed/2026-W45.md#mod-064) | Low | verified | Two new Wait components and the overview are over 100 lines | plugins/downlink/ui/src/pages/requests/IdBox.tsx:15 |
| [MOD-066](closed/2026-W45.md#mod-066) | Low | verified | The Requests list filters every request for each company, with two queries per request | plugins/downlink/backend/src/requests/view.rs:206 |
| [MOD-067](closed/2026-W45.md#mod-067) | Low | verified | The received day is worked out twice in Rust | plugins/downlink/backend/src/requests/view.rs:29 |
| [MOD-068](closed/2026-W45.md#mod-068) | Low | verified | Ask keeps its own hand list of rights | plugins/downlink/ui/src/pages/requests/AskStep.tsx:10 |
| [ERR-011](closed/2026-W45.md#err-011) | Low | verified | The company import tool's public functions return a bare String | plugins/downlink/tools/companies/src/lib.rs:72 |
| [CMT-016](closed/2026-W45.md#cmt-016) | Low | verified | Store helpers whose names do not say what they do have no comment | plugins/downlink/backend/src/requests/store.rs:95 |
| [STD-007](closed/2026-W45.md#std-007) | Low | verified | Model text reaches the terminal unfiltered when the catalog's model step fails | plugins/uplink/tools/catalog/src/model_step.rs:153 |
| [MOD-049](closed/2026-W45.md#mod-049) | Medium | verified | StepHelp is copied byte for byte into each plugin UI | plugins/downlink/ui/src/StepHelp.tsx:1 |
| [MOD-050](closed/2026-W45.md#mod-050) | Low | verified | Where you live's status is worked out twice, and Prepare's Companies note is fixed text | plugins/downlink/ui/src/pages/prepare/Prepare.tsx:20 |
| [NAME-006](closed/2026-W45.md#name-006) | Low | verified | "Place" means a journey position in core and a country in Downlink | plugins/downlink/backend/src/residence.rs:43 |
| [TEST-005](closed/2026-W45.md#test-005) | Low | verified | The committed coverage check reads only Uplink's file | tools/testdata/src/coverage.rs:280 |
| [MOD-052](closed/2026-W45.md#mod-052) | Low | verified | Laws::law has no caller | plugins/downlink/backend/src/laws.rs:122 |
| [MOD-053](closed/2026-W45.md#mod-053) | Low | verified | Which country names take "the" is a hand list in the UI | plugins/downlink/ui/src/pages/places.ts:4 |
| [CMT-014](closed/2026-W45.md#cmt-014) | Low | verified | Two comments disagree on which chunk brings the overview's counts | plugins/downlink/backend/src/lib.rs:37 |
| [UI-007](closed/2026-W45.md#ui-007) | Low | verified | AppLogo uses an inline style for a fixed value | apps/desktop/src/shell/AppLogo.tsx:6 |
| [MOD-048](closed/2026-W45.md#mod-048) | Medium | verified | Journey status is copied into each plugin | plugins/downlink/backend/src/lib.rs:27 |
| [MOD-055](closed/2026-W45.md#mod-055) | Low | verified | companies/mine.rs holds validation, search, and storage in one 657-line file | plugins/downlink/backend/src/companies/mine.rs:1 |
| [ERR-008](closed/2026-W45.md#err-008) | Low | verified | Two company-screen calls drop a failure without a message | plugins/downlink/ui/src/pages/prepare/AddCompany.tsx:40 |
| [MOD-056](closed/2026-W45.md#mod-056) | Low | verified | pick folds every name on the list once per picked company | plugins/downlink/backend/src/companies/mine.rs:303 |
| [MOD-057](closed/2026-W45.md#mod-057) | Low | verified | The ways a company takes requests are worked out twice | plugins/downlink/backend/src/requests/mod.rs:584 |
| [MOD-058](closed/2026-W45.md#mod-058) | Low | verified | SendStep and LetterStep are over 100 lines each | plugins/downlink/ui/src/pages/requests/SendStep.tsx:30 |
| [ERR-009](closed/2026-W45.md#err-009) | Info | verified | mark_sent checks 'already sent' outside the write | plugins/downlink/backend/src/requests/mod.rs:460 |
| [SEC-046](closed/2026-W45.md#sec-046) | Low | verified | Two shipped regulator complaint pages are plain http, and the test allows it | plugins/downlink/data/laws/gdpr.toml:210 |
| [MOD-045](closed/2026-W45.md#mod-045) | Low | verified | The plugin id is a string literal in many places | apps/desktop/src-tauri/src/commands/gmail/mod.rs:14 |
| [NAME-005](closed/2026-W45.md#name-005) | Low | verified | Commands and constants still say gmail for the plugin whose id is uplink | docs/app/architecture.md:102 |
| [UI-005](closed/2026-W45.md#ui-005) | Low | verified | The Cloud service group disappears when its load fails, and shows nothing while it waits | apps/desktop/src/routes/settings/CloudGroup.tsx:37 |
| [UI-006](closed/2026-W45.md#ui-006) | Low | verified | Accent swatches hard-code the dark-scheme colors | apps/desktop/src/routes/settings/Settings.tsx:26 |
| [CMT-013](closed/2026-W45.md#cmt-013) | Low | verified | The job gate's public pieces have no comment | crates/core/src/jobs.rs:18 |
| [UI-001](closed/2026-W45.md#ui-001) | Low | verified | Raw shadows and radii in stylesheets | packages/ui-kit/src/Switch.module.css:7 |
| [TEST-003](closed/2026-W45.md#test-003) | Medium | verified | New limits and a UI rule have no test | crates/core/src/ai/proposal.rs:16 |
| [ERR-002](closed/2026-W45.md#err-002) | Medium | verified | Library and storage text reaches the user as it is | plugins/uplink/backend/src/moving/save.rs:115 |
| [MOD-030](closed/2026-W45.md#mod-030) | Medium | verified | The same status is worked out in several places, some from display text | plugins/uplink/ui/src/pages/move/Copy.tsx:292 |
| [MOD-047](closed/2026-W45.md#mod-047) | Low | verified | The gh release view field list is written twice, and the exported copy is never used | tools/release/publish.mjs:17 |
| [SEC-045](closed/2026-W45.md#sec-045) | Low | verified | Publish checks that each installer has a .sig but never verifies it | tools/release/publish.mjs:35 |
| [SEC-042](closed/2026-W45.md#sec-042) | Medium | verified | The release build runs downloads nobody checks, and then signs the installers | .github/workflows/build.yml:82 |
| [SEC-043](closed/2026-W45.md#sec-043) | Low | verified | Nothing checks that the bundler used the pre-checked AppImage tools | .github/workflows/build.yml:94 |
| [SEC-044](closed/2026-W45.md#sec-044) | Low | superseded | The Windows SDK tree hash covers the real files but not where the links point | .github/workflows/build.yml:121 |
| [ERR-004](closed/2026-W45.md#err-004) | Medium | verified | One failed mailbox check stops the watch for good | plugins/degoogle-gmail/backend/src/finish/watch.rs:282 |
| [MOD-037](closed/2026-W45.md#mod-037) | Medium | verified | On the checklist is defined three times, and a service accepted from the watch cannot be moved | plugins/degoogle-gmail/backend/src/services/placement.rs:446 |
| [MOD-038](closed/2026-W45.md#mod-038) | Low | verified | A shown proposal rebuilds the whole checklist on every poll, and Move polls each second with nothing running | crates/core/src/ai/chat.rs:355 |
| [ERR-005](closed/2026-W45.md#err-005) | Low | verified | Changing a line permission while its server is down erases the pick | crates/core/src/ai/tool_uses.rs:162 |
| [UI-003](closed/2026-W45.md#ui-003) | Low | verified | A tool line says no tool fits when the server was not asked or did not answer | apps/desktop/src/routes/ToolUses.tsx:36 |
| [UI-004](closed/2026-W45.md#ui-004) | Low | verified | The tool lists show nothing while they wait | apps/desktop/src/routes/settings/ToolServerRows.tsx:23 |
| [CMT-010](closed/2026-W45.md#cmt-010) | Low | verified | A comment sits on the wrong function, and three lines no longer hold | plugins/degoogle-gmail/backend/src/services/guide_proposal.rs:151 |
| [MOD-039](closed/2026-W45.md#mod-039) | Low | verified | Long components that MOD-031 did not cover | plugins/degoogle-gmail/ui/src/pages/accounts/Accounts.tsx:37 |
| [MOD-040](closed/2026-W45.md#mod-040) | Low | verified | The test helper installed is copied five times in one crate | plugins/degoogle-gmail/backend/src/lib.rs:320 |
| [STD-004](closed/2026-W45.md#std-004) | Medium | verified | The Overview shows fixed statuses, and a rule against that | `Overview.tsx:116` |
| [ERR-001](closed/2026-W45.md#err-001) | Medium | verified | A failed copy, send, or archive job shows no reason, and a failed copy can stick | `copy/run.rs:72` |
| [NAME-002](closed/2026-W45.md#name-002) | Low | verified | "Tool" means two different things in the assistant code | `proposal.rs:51` |
| [NAME-003](closed/2026-W45.md#name-003) | Low | verified | Three words in the list have a second meaning in code | `watch.rs:50` |
| [DEP-011](closed/2026-W45.md#dep-011) | Low | verified | async-executor 1.14.0 is yanked | Cargo.lock:236 |
| [SEC-041](closed/2026-W45.md#sec-041) | Low | verified | The catalog model step runs in a temp folder with a name anyone can guess | tools/catalog/src/model_step.rs:138 |
| [CMT-012](closed/2026-W45.md#cmt-012) | Low | verified | Five public functions in the catalog TUI have no comment | tools/catalog/src/tui/app.rs:74 |
| [ERR-007](closed/2026-W45.md#err-007) | Low | verified | The catalog model step returns a bare String error | tools/catalog/src/model_step.rs:35 |
| [TEST-004](closed/2026-W45.md#test-004) | Low | verified | page_addresses drops a real page when a picture word is earlier on its line | crates/core/src/ai/tool_uses.rs:336 |
| [CMT-011](closed/2026-W45.md#cmt-011) | Low | verified | public_https says it keeps the tool off this computer, and it does not | tools/catalog/src/checks.rs:146 |
| [ERR-006](closed/2026-W45.md#err-006) | Low | verified | The catalog screens hide a read failure, and every spawn error says not installed | tools/catalog/src/tui/app.rs:124 |
| [STD-006](closed/2026-W45.md#std-006) | Medium | verified | The catalog model step can read and write any file while it reads web pages | tools/catalog/src/tui/model.rs:7 |
| [UI-002](closed/2026-W45.md#ui-002) | Low | verified | Inline styles with fixed values | `appState.tsx:90` |
| [SEC-040](closed/2026-W45.md#sec-040) | Low | verified | The panel says nothing is sent while a search on Allow is on its way | apps/desktop/src/shell/panelNotes.ts:5 |
| [SEC-039](closed/2026-W45.md#sec-039) | Low | verified | A line on Allow moves to another server tool when its pick is not listed | crates/core/src/ai/tool_uses.rs:114 |
| [SEC-038](closed/2026-W45.md#sec-038) | Low | verified | Uninstall keeps Allow, while a reinstall says it asks each time | crates/core/src/lifecycle.rs:96 |
| [SEC-037](closed/2026-W45.md#sec-037) | Low | verified | A restored backup brings Allow, so a service name goes to a restored server with no question | crates/core/src/data_folder/backup.rs:255 |
| [SEC-036](closed/2026-W45.md#sec-036) | Low | verified | answer_tool_ask checks neither the plugin nor the assistant setting | crates/core/src/ai/proposal.rs:223 |
| [SEC-035](closed/2026-W45.md#sec-035) | Medium | verified | A proposal waiting on Ask each time keeps the model it started with | crates/core/src/ai/proposal.rs:99 |
| [STD-005](closed/2026-W45.md#std-005) | Low | verified | The advisory scans leave out fuzz/Cargo.lock, which resolves a different zip from the app | .claude/skills/code-review-ledger/SKILL.md:66 |
| [CMT-009](closed/2026-W45.md#cmt-009) | Low | verified | Comments that no longer hold | `tell.rs:215` |
| [CMT-008](closed/2026-W45.md#cmt-008) | Low | verified | Public functions with no one-line comment | `structure.txt` |
| [MOD-032](closed/2026-W45.md#mod-032) | Low | verified | Three backend functions hold several jobs | `copy/run.rs:19` |
| [ARCH-004](closed/2026-W44.md#arch-004) | Low | verified | Journey rules are back in the shell's Gmail commands and start-up | `prepare.rs:157` |
| [MOD-036](closed/2026-W45.md#mod-036) | Low | verified | The plugin's most-changed file is mostly migrations and re-exports | `lib.rs:122` |
| [MOD-035](closed/2026-W45.md#mod-035) | Low | verified | Moving between parts is written by hand in seven places, in two forms | `Overview.tsx:26` |
| [MOD-033](closed/2026-W45.md#mod-033) | Low | verified | Unused types, a state nothing writes, and an unused dependency | `jobs.rs:8` |
| [MOD-029](closed/2026-W45.md#mod-029) | Medium | verified | Checklist order scans the list inside a sort, and runs every second | `placement.rs:223` |
| [TEST-002](closed/2026-W45.md#test-002) | Medium | verified | UI logic has no test, and the test command covers only the ui-kit | `package.json:12` |
| [TEST-001](closed/2026-W45.md#test-001) | Medium | verified | Limits and fixes with no test | `chat.rs:28` |
| [ERR-003](closed/2026-W45.md#err-003) | Low | verified | Public archive functions return a bare String | `archive.rs:80` |
| [MOD-034](closed/2026-W45.md#mod-034) | Low | verified | Opening the picked archive is written six times | `takeout.rs:211` |
| [MOD-028](closed/2026-W45.md#mod-028) | Medium | verified | The archive walk is written three times, and the tgz copy lost its progress | `archive.rs:120` |
| [MOD-031](closed/2026-W45.md#mod-031) | Medium | verified | Page components hold their state, rules, and every branch in one body | `Checklist.tsx:23` |
| [SEC-021](closed/2026-W45.md#sec-021) | Medium | verified | A Takeout read keeps every distinct header value, and re-copies the sets every 32 messages | `mail_pass.rs:81` |
| [SEC-023](closed/2026-W45.md#sec-023) | High | verified | A restored backup decides where the keychain's mail passwords go, and the watch sends one with no click | `imap.rs:71` |
| [SEC-024](closed/2026-W45.md#sec-024) | Medium | verified | A paused job in a backup runs on Resume, with restored paths and recipients, and skips the send confirmation | `jobs.rs:274` |
| [SEC-026](closed/2026-W45.md#sec-026) | Medium | verified | The service scan has no limit on rows, and rewrites all of them every 32 messages | `scan.rs:160` |
| [SEC-027](closed/2026-W45.md#sec-027) | Medium | verified | The mailbox watch holds every INBOX header block in memory, unattended | `imap.rs:287` |
| [SEC-028](closed/2026-W45.md#sec-028) | Medium | verified | Service names go into the Markdown table unescaped | `export.rs:185` |
| [SEC-029](closed/2026-W45.md#sec-029) | Medium | verified | The sender topic sends a stranger's name to the model with no length limit | `assistant.rs:107` |
| [SEC-030](closed/2026-W45.md#sec-030) | Low | verified | A draft sends mail-derived text and earlier model output as the user's own words | `actions.rs:133` |
| [SEC-031](closed/2026-W45.md#sec-031) | Low | verified | A restored Ollama address gets questions and topic data with no new consent | `panel.rs:101` |
| [SEC-032](closed/2026-W45.md#sec-032) | Low | verified | Saved mail files use default permissions, and a failed save leaves its part | `files.rs:71` |
| [SEC-033](closed/2026-W45.md#sec-033) | Low | verified | HTTP clients follow a system proxy, including for this computer | `net.rs:25` |
| [SEC-034](closed/2026-W45.md#sec-034) | Low | verified | The panel leaves the tool out when the model is not local | `AssistantPanel.tsx:272` |
| [CMT-004](closed/2026-W44.md#cmt-004) | Low | verified | Working functions in the assistant files have no one-line comment | `Shell.tsx:169` |
| [CMT-007](closed/2026-W45.md#cmt-007) | Low | verified | Working functions in files in this change have no one-line comment | `guide.rs:67` |
| [SEC-025](closed/2026-W45.md#sec-025) | Low | accepted-risk | The runner program is never checked after its first unpack, and a chosen data folder brings its own | `models.rs:386` |
| [SEC-020](closed/2026-W45.md#sec-020) | High | verified | A restored backup decides where the keychain's cloud key goes | `cloud.rs:271` |
| [SEC-022](closed/2026-W45.md#sec-022) | Low | verified | The mark that keeps local messages from a cloud service can be cleared on a move back | `chat.rs:412` |
| [MOD-020](closed/2026-W45.md#mod-020) | Info | verified | The https scheme check is repeated in one file | `guide_proposal.rs:168` |
| [MOD-021](closed/2026-W45.md#mod-021) | Low | verified | chat.rs keeps the assistant's shared types above its logic | `chat.rs:25` |
| [MOD-022](closed/2026-W45.md#mod-022) | Low | verified | The Gmail UI has a file named constants.ts, holding a third hand copy of the tool ids | `constants.ts` |
| [MOD-023](closed/2026-W45.md#mod-023) | Low | verified | The no-redirect HTTP client is written by hand at each call | `chat.rs:274` |
| [MOD-024](closed/2026-W45.md#mod-024) | Low | verified | A proposal's state is three fields reset in three places, and starting a question is written three times | `proposal.rs:70` |
| [MOD-025](closed/2026-W45.md#mod-025) | Info | verified | read_with and save_with are test seams with no test | `guide_proposal.rs:253` |
| [MOD-026](closed/2026-W45.md#mod-026) | Low | verified | "A blank label becomes the address" is written three times | `guide_proposal.rs:321` |
| [MOD-027](closed/2026-W45.md#mod-027) | Low | verified | apps/desktop/src/routes is past the CS-FOLDER line, with a Settings group in it | `routes/` |
| [STD-003](closed/2026-W45.md#std-003) | Low | verified | Add a rule that text from mail reaching a model is marked as data | `guide_proposal.rs:125` |
| [CMT-006](closed/2026-W45.md#cmt-006) | Info | verified | Two cloud helpers have no one-line comment | `cloud.rs:45` |
| [SEC-019](closed/2026-W45.md#sec-019) | Medium | verified | A cloud key could go over plain http on a private network | `cloud.rs:111` |
| [SEC-002](closed/2026-W44.md#sec-002) | Medium | verified | Archive entries, lines, and messages are read into memory with no size cap | `contacts.rs` |
| [SEC-009](closed/2026-W44.md#sec-009) | Medium | verified | A .tgz member's long name or PAX block has no size cap | `tar_records.rs` |
| [SEC-015](closed/2026-W44.md#sec-015) | Low | verified | One vCard can hold unlimited addresses, and the duplicate check is quadratic | `contacts.rs` |
| [SEC-016](closed/2026-W44.md#sec-016) | Low | verified | IMAP limits trust the server's stated size, or apply after the data is in memory | `pass.rs` |
| [SEC-017](closed/2026-W44.md#sec-017) | Low | verified | A Date header's zone can put a quote into the APPEND command | `mbox.rs` |
| [SEC-010](closed/2026-W44.md#sec-010) | Medium | verified | The panel can say "Nothing is sent anywhere" while the question goes to Ollama | `panel.rs:80` |
| [MOD-014](closed/2026-W44.md#mod-014) | Medium | verified | The runner's process code sits in the download file, and a starting model holds a lock | `runner.rs:46` |
| [SEC-011](closed/2026-W44.md#sec-011) | Low | verified | The runner takes requests from anything that can reach its loopback port | `fetch.rs:219` |
| [SEC-012](closed/2026-W44.md#sec-012) | Low | verified | Chat sends to the saved address without checking it again | `chat.rs:146` |
| [SEC-014](closed/2026-W44.md#sec-014) | Low | verified | Three assistant commands do not check the plugin is installed and on | `chat.rs:236` |
| [MOD-018](closed/2026-W44.md#mod-018) | Low | verified | Core's integration tests repeat the sample plugin and the stand-in server | `tests/stand_ins/mod.rs` |
| [NAME-001](closed/2026-W45.md#name-001) | Low | verified | A test-data function is named for a spec row | `scenarios.rs:287` |
| [CMT-005](closed/2026-W45.md#cmt-005) | Low | verified | New assistant functions have no one-line comment | `tools.rs:28` |
| [SEC-008](closed/2026-W44.md#sec-008) | Medium | verified | A chat reply has no total size limit | `chat.rs:167` |
| [SEC-013](closed/2026-W44.md#sec-013) | Low | verified | Conversations travel in plain http on the local network | `assistant.rs:88` |
| [ARCH-007](closed/2026-W44.md#arch-007) | Low | verified | Starting the watch again still decides in the shell | `finish.rs:64` |
| [MOD-015](closed/2026-W44.md#mod-015) | Low | verified | jobs.rs keeps its own copy of opening a plugin's database | `jobs.rs:377` |
| [MOD-016](closed/2026-W44.md#mod-016) | Low | verified | Pieces of the job list are kept in feature modules | `models.rs:23` |
| [CMT-003](closed/2026-W44.md#cmt-003) | Low | verified | Comments that no longer hold, and a field no screen reads | `settings.rs:50` |
| [MOD-012](closed/2026-W44.md#mod-012) | Medium | verified | Small UI pieces are copied, or kept inside one page | `Shell.tsx:166` |
| [MOD-017](closed/2026-W44.md#mod-017) | Low | verified | The Gmail UI has a second size format | `format.ts:12` |
| [MOD-019](closed/2026-W44.md#mod-019) | Low | verified | The test-data plugin folder is past the CS-FOLDER line | `degoogle_gmail/` |
| [MOD-013](closed/2026-W44.md#mod-013) | Low | verified | Mixed folders are past the CS-FOLDER line | `crates/core/src` |
| [SEC-004](closed/2026-W44.md#sec-004) | High | verified | A crafted backup can put a program in the runner folder, and the next launch starts it | `backup.rs:213` |
| [ARCH-005](closed/2026-W44.md#arch-005) | Medium | verified | The test-data CLI's GreenMail command, scenario list, and `pnpm try` name Gmail | `main.rs:120` |
| [ARCH-006](closed/2026-W44.md#arch-006) | Medium | verified | Plugin tests write their own mailboxes and open no fixture file | `lib.rs:532` |
| [MOD-008](closed/2026-W44.md#mod-008) | Medium | verified | mbox.rs and copy.rs are above 600 lines without their tests | `mail/mbox.rs`, `moving/copy.rs` |
| [MOD-009](closed/2026-W44.md#mod-009) | Medium | verified | The two mail sources repeat their passes and their stored summary | `takeout/mail_pass.rs` |
| [MOD-005](closed/2026-W44.md#mod-005) | Medium | verified | Four Rust files are above 600 lines without their tests | `services/scan.rs`, `moving.rs` |
| [SEC-005](closed/2026-W44.md#sec-005) | Medium | verified | The backup limit counts compressed bytes, so a small backup can unpack without limit | `backup.rs:172` |
| [SEC-006](closed/2026-W44.md#sec-006) | Medium | verified | A .tgz Takeout has no limit on how many entries are listed | `archive.rs:457` |
| [MOD-011](closed/2026-W44.md#mod-011) | Medium | verified | Core copies small pieces, or keeps a shared one in a feature module | `models.rs:235` |
| [MOD-010](closed/2026-W44.md#mod-010) | Medium | verified | The busy and error wrapper is written 30 times across the UI | `Accounts.tsx:155` |
| [MOD-003](closed/2026-W44.md#mod-003) | Medium | verified | The polling loop and error-text code are repeated across the UI | `TellContacts.tsx:53` |
| [MOD-007](closed/2026-W44.md#mod-007) | Medium | verified | Three copies of the web-address rule and of `counted` | `catalog.rs:374` |
| [CMT-001](closed/2026-W44.md#cmt-001) | Low | verified | Comments and one permission line say things that are no longer true | `manifest.toml:26` |
| [DEP-008](closed/2026-W44.md#dep-008) | Low | accepted-risk | crypto-bigint 0.5.5 has a timing advisory, with no fix on the age path | `RUSTSEC-2026-0387` |
| [DEP-009](closed/2026-W44.md#dep-009) | Low | accepted-risk | basic-toml is unmaintained, through age's translation macros | `RUSTSEC-2026-0374` |
| [CMT-002](closed/2026-W44.md#cmt-002) | Info | superseded | Many functions have no one-line comment | `jobs.rs` |
| [SEC-001](closed/2026-W44.md#sec-001) | High | verified | A non-ASCII Date or Subject header panics the scan and stops every job | `scan.rs:802` |
| [SEC-003](closed/2026-W44.md#sec-003) | Low | verified | The checklist export writes to a path from the webview, outside save targets | `commands.rs:799` |
| [DEP-001](closed/2026-W44.md#dep-001) | High | verified | quick-xml 0.38.4 has two advisories, one reachable from a filter file | `Cargo.toml:45` |
| [DEP-002](closed/2026-W44.md#dep-002) | High | verified | zip 2.6.1 has six advisories, none reachable by how the app reads archives | `Cargo.toml:35` |
| [ARCH-001](closed/2026-W44.md#arch-001) | High | verified | The Gmail plugin UI depends on Tauri plugin packages directly | `package.json:18` |
| [ARCH-002](closed/2026-W44.md#arch-002) | Medium | verified | The shell's commands.rs holds Gmail workflow logic | `commands.rs:251` |
| [ARCH-003](closed/2026-W44.md#arch-003) | Medium | verified | The test-data CLI's archive command is Gmail-only | `main.rs:16` |
| [MOD-001](closed/2026-W44.md#mod-001) | Medium | verified | commands.rs is 850 lines, and one plugin command touches four hand-edited files | `commands.rs` |
| [MOD-002](closed/2026-W44.md#mod-002) | Medium | verified | The multi-part archive finder is copied between core and the plugin | `files.rs:292` |
| [MOD-004](closed/2026-W44.md#mod-004) | Medium | verified | Accounts.tsx is 1146 lines and Move.tsx is 761 | `Accounts.tsx`, `Move.tsx` |
| [MOD-006](closed/2026-W44.md#mod-006) | Medium | verified | The part-page breadcrumb and title are copied, and Move borrows Prepare's stylesheet | `Prepare.tsx:195` |
| [DEP-004](closed/2026-W44.md#dep-004) | Low | accepted-risk | glib 0.18.5 is marked unsound | `RUSTSEC-2024-0429` |
| [DEP-005](closed/2026-W44.md#dep-005) | Low | accepted-risk | paste and proc-macro-error are unmaintained build-time macros | `RUSTSEC-2024-0436` |
| [DEP-006](closed/2026-W44.md#dep-006) | Low | accepted-risk | zbus_names, zvariant, and zvariant_derive are unmaintained, on the keychain path | `RUSTSEC-2026-0371` |
| [DEP-007](closed/2026-W44.md#dep-007) | Info | accepted-risk | Direct dependencies behind their newest release, with no advisory | `direct-outdated.py` |
| [STD-001](closed/2026-W44.md#std-001) | Info | verified | Look at grouping a folder with more than 10 code files | `docs/workflow/code-standards.md` |
| [STD-002](closed/2026-W44.md#std-002) | Info | verified | Exempt tests, plain getters, and one-line trait methods from CS-CMT | `docs/workflow/code-standards.md` |
