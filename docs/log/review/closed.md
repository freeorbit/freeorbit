# Closed review findings

The full record of each closed finding, newest first. Statuses rejected, accepted-risk, accepted-cost. Only the `code-review-ledger` skill writes this file.

Nothing reads this file in full. The Summary has one row per closed finding, newest first, with the same columns as [review-findings.md](findings.md). Search it for a path or a few title words, then read that ID's details.

Verified and superseded findings are not kept here; git history has them. Highest IDs used, so none is used again: ARCH-016, CMT-126, DATA-010, DEP-035, E2E-051, ERR-110, MOD-432, NAME-034, PERF-108, SEC-131, STD-025, STYLE-001, TEST-090, TYPES-002, UI-062.

## Summary

| ID | Severity | Status | Title | Where |
| --- | --- | --- | --- | --- |
| [DEP-035](closed/2026-W50.md#dep-035) | Low | accepted-risk | css-what 7.0.0 in the site build carries three advisories | pnpm-lock.yaml:1328 |
| [MOD-408](closed/2026-W49.md#mod-408) | Low | rejected | Each look choice is listed five times in look.rs, plus a re-export | crates/core/src/app/look.rs:81 |
| [UI-057](closed/2026-W49.md#ui-057) | Info | rejected | The accent swatches list Amber last, though it is now the default | apps/desktop/src/routes/settings/AppearanceSection.tsx:13 |
| [PERF-070](closed/2026-W49.md#perf-070) | Low | accepted-cost | A change to one request redraws all Requests rows | plugins/downlink/ui/src/pages/requests/Requests.tsx:92 |
| [TEST-081](closed/2026-W49.md#test-081) | Low | rejected | Prepare's keep-the-opened-step guard has no test | `plugins/uplink/ui/src/pages/prepare/Prepare.tsx:42` |
| [MOD-237](closed/2026-W49.md#mod-237) | Low | rejected | Three Uplink test-data tests run past 100 lines, checking many states in turn | plugins/uplink/tools/testdata/src/move_mail/tests.rs:388 |
| [MOD-287](closed/2026-W49.md#mod-287) | Low | rejected | read_folders is 134 lines | plugins/uplink/backend/src/gmail_imap/mod.rs:374 |
| [MOD-290](closed/2026-W49.md#mod-290) | Low | rejected | Downlink's Ways is 114 lines and changed since MOD-206 left it for its next change | plugins/downlink/ui/src/pages/requests/send/Ways.tsx:33 |
| [MOD-344](closed/2026-W49.md#mod-344) | Low | rejected | find_row and check_reply keep growing | plugins/uplink/backend/src/services/guides/list.rs:375 |
| [MOD-249](closed/2026-W49.md#mod-249) | Low | rejected | Ten more changed components are over 100 lines | apps/desktop/src/shell/assistant/AssistantPanel.tsx:124 |
| [MOD-371](closed/2026-W49.md#mod-371) | Low | rejected | The settings folder holds 16 code files, nine of them the Assistant section's | apps/desktop/src/routes/settings/ |
| [MOD-378](closed/2026-W49.md#mod-378) | Low | rejected | TellContacts is 112 lines since the PinnedFoot wrap | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:80 |
| [MOD-380](closed/2026-W49.md#mod-380) | Low | rejected | Catalog is 114 lines, over 100 | apps/desktop/src/routes/catalog/Catalog.tsx:25 |
| [MOD-279](closed/2026-W49.md#mod-279) | Low | rejected | specta_builder is 201 lines | apps/desktop/src-tauri/src/lib.rs |
| [MOD-390](closed/2026-W49.md#mod-390) | Low | rejected | Setup is 145 lines | apps/desktop/src/routes/setup/Setup.tsx:30 |
| [PERF-046](closed/2026-W49.md#perf-046) | Low | accepted-cost | Gmail sign-in and the copy's count send one STATUS per folder | plugins/uplink/backend/src/gmail_imap/mod.rs:260 |
| [SEC-123](closed/2026-W49.md#sec-123) | Low | rejected | The setup's Updates note says the app makes no connection of its own, untrue on Run setup again with Uplink's watch on | apps/desktop/src/routes/setup/Setup.tsx:122 |
| [MOD-387](closed/2026-W48.md#mod-387) | Info | rejected | The setup step's stored words are written three times | crates/core/src/storage/settings.rs:452 |
| [MOD-385](closed/2026-W48.md#mod-385) | Low | rejected | The setup page imports the first-run page's CSS module | apps/desktop/src/routes/setup/Setup.tsx:21 |
| [SEC-116](closed/2026-W48.md#sec-116) | Info | accepted-risk | The site deploy key stays in the site checkout's git config for the rest of the job | .github/workflows/publish.yml:76 |
| [STD-019](closed/2026-W48.md#std-019) | Info | rejected | Nothing checks that the licence map, REUSE.toml, and package fields agree | REUSE.toml:1 |
| [SEC-111](closed/2026-W48.md#sec-111) | Low | accepted-risk | npx wf can fetch an unrelated npm package where the kit is not installed | .workflow/config.json:364 |
| [MOD-300](closed/2026-W48.md#mod-300) | Info | rejected | The gallery's types.ts also holds two helpers | apps/desktop/src/gallery/types.ts:39 |
| [MOD-297](closed/2026-W48.md#mod-297) | Low | rejected | The column that lets a Placeholder fill its pane is written five times | packages/ui-kit/src/feedback/Placeholder/Placeholder.module.css:4 |
| [UI-030](closed/2026-W47.md#ui-030) | Low | rejected | Tell's No contacts match stays a paragraph | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:219 |
| [PERF-048](closed/2026-W47.md#perf-048) | Low | accepted-cost | Prepare status lists the chosen files' folders and stats each file on every refetch | plugins/uplink/backend/src/takeout/chosen.rs:330 |
| [SEC-007](closed/2026-W47.md#sec-007) | Low | accepted-risk | The app's backup and data-folder commands take raw paths from the webview | `data.rs:47` |
| [DEP-010](closed/2026-W47.md#dep-010) | Info | accepted-risk | More packages behind their newest release, beyond DEP-007's list | `direct-outdated.txt` |
| [MOD-242](closed/2026-W47.md#mod-242) | Low | rejected | Three Uplink UI files past 400 lines after the split | plugins/uplink/ui/src/pages/accounts/tell/TellContacts.tsx:1 |
| [PERF-037](closed/2026-W47.md#perf-037) | Low | accepted-cost | Accounts compares each read as JSON to skip an unchanged redraw | plugins/uplink/ui/src/pages/accounts/Accounts.tsx:55 |
| [PERF-020](closed/2026-W47.md#perf-020) | Low | accepted-cost | Downlink export runs about six queries per request after reading them all | plugins/downlink/backend/src/export.rs:50 |
| [PERF-013](closed/2026-W47.md#perf-013) | Low | accepted-cost | A streaming chat re-sends and re-parses the whole conversation every 200 ms | apps/desktop/src/shell/assistant/useAssistantPanel.ts:40 |
| [PERF-010](closed/2026-W47.md#perf-010) | Low | accepted-cost | The app ships one 708 KB script plus woff fonts no webview loads | apps/desktop/src/main.tsx:3 |
| [STD-015](closed/2026-W47.md#std-015) | Low | accepted-risk | Kit: a sign-off bypass line can be forged with an admin's handle | freeorbit-workflow/lib/signoffs.mjs:61 |
| [PERF-033](closed/2026-W47.md#perf-033) | Low | accepted-cost | The copy's progress message changes at every checkpoint, so the report throttle no longer applies | plugins/uplink/backend/src/moving/copy/run.rs:67 |
| [DEP-017](closed/2026-W47.md#dep-017) | Low | accepted-risk | chrono is unmaintained, through async-imap and rmcp | Cargo.lock:711 |
| [TEST-037](closed/2026-W47.md#test-037) | Info | rejected | Merged datasets' marker blocks are hand-kept and unchecked | tools/testdata/src/downlink/optional_ai/mod.rs:23 |
| [TEST-036](closed/2026-W47.md#test-036) | Low | rejected | The ERR-065 turn-off guard in send_chat has no test | crates/core/src/ai/chat.rs:434 |
| [TEST-031](closed/2026-W46.md#test-031) | Info | rejected | A scan-class test restates the spec's values in the test | plugins/uplink/backend/src/services/scan/organizations/tests.rs:89 |
| [MOD-145](closed/2026-W46.md#mod-145) | Low | rejected | An area id that prefixes another could mix their frames | kit lib/design/docchecks.mjs |
| [STD-013](closed/2026-W46.md#std-013) | Info | rejected | The question-pictures port is fixed at 8765 with no conflict handling | kit lib/design/view.mjs |
| [DEP-014](closed/2026-W46.md#dep-014) | Info | rejected | workflow-init runs the kit from a tag, which can move | kit plugins/core/skills/workflow-init/SKILL.md |
| [MOD-140](closed/2026-W46.md#mod-140) | Medium | rejected | The kit's AGENTS.md data slot has no closing marker | kit docs/root/AGENTS.md |
| [DEP-013](closed/2026-W46.md#dep-013) | Medium | rejected | Freeorbit still pinned kit v0.19.0 while its scripts call v0.20.0's commands | package.json |
| [ERR-031](closed/2026-W46.md#err-031) | Low | rejected | The threat-model check reads Done as stepWords[0] | kit lib/docs/check.mjs checkThreatModel |
| [STD-012](closed/2026-W46.md#std-012) | Info | accepted-risk | No boundary row for the test driver's inspector and /tmp state | kit lib/app/driver.mjs:35,52,91,232-235,540; docs/app/threat-model.md:24,45 |
| [SEC-061](closed/2026-W45.md#sec-061) | Low | accepted-risk | The release job installs the kit it never uses, and keeps the deploy key through signing | .github/workflows/release.yml:54 |
| [SEC-062](closed/2026-W45.md#sec-062) | Info | accepted-risk | The Claude plugin pin is a tag, while the lockfile pins a commit | .claude/settings.json:10 |
| [MOD-088](closed/2026-W45.md#mod-088) | Info | rejected | Every guide command has a one-line twin that only passes the shipped catalog | plugins/uplink/backend/src/services/guide.rs:176 |
| [DEP-012](closed/2026-W45.md#dep-012) | Low | accepted-risk | pin-utils is unmaintained, through async-imap | RUSTSEC-2026-0441 |
| [ARCH-009](closed/2026-W45.md#arch-009) | Info | rejected | Target lives in export.rs though removal also uses it | plugins/downlink/backend/src/export.rs:26 |
| [E2E-002](closed/2026-W45.md#e2e-002) | Info | rejected | One request is exported only from the remove dialog | dr-requests-ask |
| [MOD-074](closed/2026-W45.md#mod-074) | Info | rejected | export() reads each request again after listing them | plugins/downlink/backend/src/export.rs:52 |
| [SEC-025](closed/2026-W45.md#sec-025) | Low | accepted-risk | The runner program is never checked after its first unpack, and a chosen data folder brings its own | `models.rs:386` |
| [DEP-009](closed/2026-W44.md#dep-009) | Low | accepted-risk | basic-toml is unmaintained, through age's translation macros | `RUSTSEC-2026-0374` |
| [DEP-004](closed/2026-W44.md#dep-004) | Low | accepted-risk | glib 0.18.5 is marked unsound | `RUSTSEC-2024-0429` |
| [DEP-005](closed/2026-W44.md#dep-005) | Low | accepted-risk | paste and proc-macro-error are unmaintained build-time macros | `RUSTSEC-2024-0436` |
| [DEP-006](closed/2026-W44.md#dep-006) | Low | accepted-risk | zbus_names, zvariant, and zvariant_derive are unmaintained, on the keychain path | `RUSTSEC-2026-0371` |
| [DEP-007](closed/2026-W44.md#dep-007) | Info | accepted-risk | Direct dependencies behind their newest release, with no advisory | `direct-outdated.py` |
