# Downlink fixtures

Synthetic files for Downlink's test data, from `docs/plugins/downlink/test-data/` (38f). Every person uses a reserved domain, every company `.test` or `.invalid`, every reference `TEST-`, and every canary `DLCANARY-`. None of it is real.

`.claude/skills/make-test-files/scripts/generate.sh downlink none all` writes this folder again from seed 4417, so a second run matches. `generate downlink <empty|small|medium|large> --format json` writes a size profile's manifest, lists, and payload, which are not stored here.

An edge-case fixture's file holds the state it is reached from, the action, the values it varies, and what a passing run shows. A value too long to store, such as a 200,000-character reply, is a recipe for `shared::long_text`.

| File | What it is |
| --- | --- |
| `companies-v1.toml`, `companies-v2.toml` | The test company list v1 and v2 at 30 entries, in the shipped list's shape: every named entry and contact shape; v2 drops Ostrava Lamps, adds Wrenfield Post, and changes Bright Kettle's email. The plugin has no call to load them in place of the shipped list, so states add these companies by hand. DR-03, R-DR-33, R-DR-59. |
| `d22-p1.json`, `d22-p2.json` | Uplink payloads P1 (8 services, each extra field a `DLCANARY-D22-` canary) and P2 (P1 plus Fjordlys and Pellucid Notes, on 2026-05-21). DR-05, R-DR-31. |
| `d17-manifest.json` | DS-DR-17's manifest, first open: each state it starts from, read back through the plugin, and its data. DR-01, DR-02. |
| `d18-manifest.json` | DS-DR-18's manifest, overview mix: each state it starts from, read back through the plugin, and its data. DR-01. |
| `d19-manifest.json` | DS-DR-19's manifest, where you live: each state it starts from, read back through the plugin, and its data. DR-02. |
| `d20-manifest.json` | DS-DR-20's manifest, the company list: each state it starts from, read back through the plugin, and its data. DR-03. |
| `d21-manifest.json` | DS-DR-21's manifest, a company typed by hand: each state it starts from, read back through the plugin, and its data. DR-04. |
| `d22-manifest.json` | DS-DR-22's manifest, uplink payloads: each state it starts from, read back through the plugin, and its data. DR-05. |
| `d23-manifest.json` | DS-DR-23's manifest, kinds and the letter: each state it starts from, read back through the plugin, and its data. DR-06, DR-07. |
| `d24-manifest.json` | DS-DR-24's manifest, send and mark sent: each state it starts from, read back through the plugin, and its data. DR-08. |
| `d25-manifest.json` | DS-DR-25's manifest, due dates: each state it starts from, read back through the plugin, and its data. DR-09. |
| `d26-manifest.json` | DS-DR-26's manifest, what happened: each state it starts from, read back through the plugin, and its data. DR-10. |
| `d27-manifest.json` | DS-DR-27's manifest, proof of who i am: each state it starts from, read back through the plugin, and its data. DR-11. |
| `d28-manifest.json` | DS-DR-28's manifest, reminders and complaints: each state it starts from, read back through the plugin, and its data. DR-12, DR-13. |
| `d29-manifest.json` | DS-DR-29's manifest, close and check again: each state it starts from, read back through the plugin, and its data. DR-14, DR-15. |
| `d30-manifest.json` | DS-DR-30's manifest, export: each state it starts from, read back through the plugin, and its data. DR-16. |
| `d31-manifest.json` | DS-DR-31's manifest, remove: each state it starts from, read back through the plugin, and its data. DR-17. |
| `d32-manifest.json` | DS-DR-32's manifest, is the reply complete: each state it starts from, read back through the plugin, and its data. DR-18. |
| `d33-manifest.json` | DS-DR-33's manifest, my rights: each state it starts from, read back through the plugin, and its data. DR-19. |
| `d34-manifest.json` | DS-DR-34's manifest, reword a letter: each state it starts from, read back through the plugin, and its data. DR-20. |
| `pr-12.json` | typed at `downlink-four-not-sent`, Save: One row at most. After a restart there is a whole row or none. DR-04. |
| `pr-13.json` | stored at `downlink-hand-sent`, Edit: The sent request keeps the old address. Its letter as sent still holds the old value and DLCANARY-D21-1, byte for byte. DR-04. |
| `pr-14.json` | stored at `downlink-hand-sent`, Remove: It asks first, naming the request. Afterwards no canary from it is on disk. DR-04, DR-17. |
| `pr-15.json` | stored at `downlink-where-mixed-letters`, change where I live: After each move: each sent request keeps its law, regulator, and due date, and says so; Bright Kettle stays UK GDPR, the ICO, 2026-05-20; each letter as sent is the same, byte for byte; at medium, every sent request matches its manifest row from before; unedited unsent letters are redrafted under the new law, and in CH become kept by hand, with no due date; edited ones keep my text and canary, with a note to check it; back in GB, Use the template gives the GB template. DR-02, DR-07. |
| `pr-17.json` | typed at `downlink-where-mixed-letters`, Save: Where I live stays GB, never DE without a state. One change, none applied twice. DR-02. |
| `pr-18.json` | date at `downlink-where-mixed-letters`, correct sent date: It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged. DR-02, DR-08. |
| `ho-06.json` | stored at `downlink-large-mix`, hand-over: After a restart nothing from it has landed. Delivered again, all 400 land once. DR-05. |
| `ho-14.json` | date at `downlink-handover-once`, hand-over: A repeat adds nothing. P2 adds only its two new services, marked 2026-05-21 at both times. DR-05. |
| `ho-15.json` | stored at `downlink-handover-once`, remove, then hand-over: Skipped when its domain, a subdomain, or its folded name matches the removed company; only the R-DR-91 entry is on the skip list; the R-DR-35 scan finds nothing else of it. DR-05, DR-17. |
| `ho-17.json` | stored at `downlink-handover-removed`, hand-over: Added again: one Fennimore Games row. Remove everything: the skip list is empty, and P2 brings Fennimore Games back. DR-05, DR-17. |
| `d23-not-picked.json` | stored at `downlink-ask-details-kept`, open draft: Only a picked detail lands; an unpicked one reaches neither the letter nor a draft. DR-07. |
| `d23-moved-twice.json` | stored at `downlink-ask-moved-de-by`, change where I live: Unedited unsent letters end on UK GDPR, or under CH become kept by hand with no due date; the edited one keeps its text and DLCANARY-D23-5, with a note to check it, and under CH also becomes kept by hand; Bright Kettle's sent letter never changes. DR-02, DR-07. |
| `d24-after-event.json` | typed at `downlink-gb-in-flight`, correct sent date: The first two kept; 2026-04-23, after the acknowledgement, refused with the reason. DR-08, DR-10. |
| `d24-twice.json` | stored at `downlink-ask-four-drafted`, mark sent: One sent event; after a restart, sent or not sent, never half. DR-08. |
| `d25-late-edge.json` | date at `downlink-gb-in-flight`, open overview: Untouched: not late on the due day, with 0 days left; late from the day after, on the request and the overview. The other four are never late. DR-01, DR-09, DR-11. |
| `d25-post-guess.json` | typed at `downlink-ask-four-drafted`, mark sent: The guess uses the shipped days, is marked as a guess, and moves with the first correction. The entered 2026-05-13 stays through the second. DR-08, DR-09. |
| `d26-order-undo.json` | typed at `downlink-gb-in-flight`, record events, undo: One day's events list in the order entered. Undo takes back the last change entered; a second undo in a row is not offered; after a restart the undo shows in the history, and the change stays undone. DR-10. |
| `d26-two-kinds.json` | typed at `downlink-gb-closed-set`, reopen and record: The list holds each kind's items; answered in full needs every item of both kinds ticked. DR-10. |
| `d27-pause-order.json` | typed at `downlink-gb-in-flight`, record ID asked, then proof sent: After proof, a whole new period from the proof date. An earlier extension is dropped, and no extension note decides late; the history shows each pause; the status goes back to the one before this ask; an extended one goes back to extended, with the new period's due date. DR-09, DR-11. |
| `d27-drop-file.json` | typed at `downlink-wait-proof-pushback`, drop a file: Nothing is kept; the scan finds the name nowhere. DR-11. |
| `d28-attach.json` | stored at `downlink-gb-in-flight`, start complaint: The attach list names the request and each reminder as held, and the reply as mine; every date by value, in history order; undos shown as the request shows them. DR-13. |
| `d28-move.json` | typed at `downlink-gb-in-flight`, change where I live: Before: the new place's regulator, or for CH a blank regulator named before sending; the complaint cites UK GDPR. After: the kept complaint is byte for byte the same. DR-02, DR-13. |
| `d30-cut-off.json` | stored at `downlink-large-mix`, export: The failure is said; no export text outside the chosen path; the part-written file is removed. DR-16. |
| `d31-interrupt.json` | stored at `downlink-rec-remove-canaries`, remove: Cancel: nothing removed, every canary there. Stopped: all of what was named is gone, with the company's skip-list entry, or nothing is; never half. DR-17. |
| `d31-what-stays.json` | stored at `downlink-gb-closed-set`, remove: The check leaves the overview. TEST-REF-QB-01 stays on Quillon Bank and is in its next letter. DR-10, DR-15, DR-17. |
| `d32-then-tick.json` | stored at `downlink-ai-on-local`, ask, then tick: The ticks are mine; the reminder names what I left unticked and holds no answer text. DR-18. |
| `d33-steps.json` | stored at `downlink-lives-no`, ask: Each persona's own law row, and only the request on screen, or none; p-eea: the NO row; p-eu: GDPR with DE-BY; p-uk: UK GDPR; p-out: the answer names no law, and the request is kept by hand. DR-19. |
| `d34-sequence.json` | typed at `downlink-ai-on-drafted`, reword: Declined: zero calls. Template: the template letter exactly. Twice: the second prompt holds only placeholders. Hand edit: warns about the due date. Edited state: my edit -22 and the correction -21 go as written; TEST-RM-0417 does not. DR-20. |
| `ai-session-end.json` | typed at `downlink-ai-on-local`, quit and restart: After a restart the conversation is gone, and my letter is as it was; the scan finds DLCANARY-D32-1, -D32-5, -D33-1, -D34-4 nowhere, crash reports included; leaving and coming back without a quit: the conversation stays, and only the request's topic is cleared. DR-18, DR-19, DR-20. |
| `ai-off-midway.json` | stored at `downlink-ai-on-local`, turn AI off: The same step, its data as before, no AI control; no later stub call, and a late answer shows nowhere. DR-18, DR-19, DR-20. |
