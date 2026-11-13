# Downlink fixtures

Synthetic files for Downlink's test data, from `docs/plugins/downlink/test-data/` (38f). Every person uses a reserved domain, every company `.test` or `.invalid`, every reference `TEST-`, and every canary `DLCANARY-`. None of it is real.

`.claude/skills/make-test-files/scripts/generate.sh downlink none all` writes this folder again from seed 4417, so a second run matches. `generate downlink <empty|small|medium|large> --format json` writes a size profile's manifest, lists, and payload, which are not stored here.

An edge-case fixture's file holds the state it is reached from, the action, the values it varies, and what a passing run shows. A value too long to store, such as a 200,000-character reply, is a recipe for `shared::long_text`.

| File | What it is |
| --- | --- |
| `companies-v1.toml`, `companies-v2.toml` | The test company list v1 and v2 at 30 entries, in the shipped list's shape: every named entry and contact shape; v2 drops Ostrava Lamps, adds Wrenfield Post, and changes Bright Kettle's email. The plugin has no call to load them in place of the shipped list, so states add these companies by hand. DR-03, R-33, R-59. |
| `d22-p1.json`, `d22-p2.json` | Uplink payloads P1 (8 services, each extra field a `DLCANARY-D22-` canary) and P2 (P1 plus Fjordlys and Pellucid Notes, on 2026-05-21). DR-05, R-31. |
| `d17-manifest.json` | D17's manifest, first open: each state it starts from, read back through the plugin, and its data. DR-01, DR-02. |
| `d18-manifest.json` | D18's manifest, overview mix: each state it starts from, read back through the plugin, and its data. DR-01. |
| `d19-manifest.json` | D19's manifest, where you live: each state it starts from, read back through the plugin, and its data. DR-02. |
| `d20-manifest.json` | D20's manifest, the company list: each state it starts from, read back through the plugin, and its data. DR-03. |
| `d21-manifest.json` | D21's manifest, a company typed by hand: each state it starts from, read back through the plugin, and its data. DR-04. |
| `d22-manifest.json` | D22's manifest, uplink payloads: each state it starts from, read back through the plugin, and its data. DR-05. |
| `d23-manifest.json` | D23's manifest, kinds and the letter: each state it starts from, read back through the plugin, and its data. DR-06, DR-07. |
| `d24-manifest.json` | D24's manifest, send and mark sent: each state it starts from, read back through the plugin, and its data. DR-08. |
| `d25-manifest.json` | D25's manifest, due dates: each state it starts from, read back through the plugin, and its data. DR-09. |
| `d26-manifest.json` | D26's manifest, what happened: each state it starts from, read back through the plugin, and its data. DR-10. |
| `d27-manifest.json` | D27's manifest, proof of who i am: each state it starts from, read back through the plugin, and its data. DR-11. |
| `d28-manifest.json` | D28's manifest, reminders and complaints: each state it starts from, read back through the plugin, and its data. DR-12, DR-13. |
| `d29-manifest.json` | D29's manifest, close and check again: each state it starts from, read back through the plugin, and its data. DR-14, DR-15. |
| `d30-manifest.json` | D30's manifest, export: each state it starts from, read back through the plugin, and its data. DR-16. |
| `d31-manifest.json` | D31's manifest, remove: each state it starts from, read back through the plugin, and its data. DR-17. |
| `d32-manifest.json` | D32's manifest, is the reply complete: each state it starts from, read back through the plugin, and its data. DR-18. |
| `d33-manifest.json` | D33's manifest, my rights: each state it starts from, read back through the plugin, and its data. DR-19. |
| `d34-manifest.json` | D34's manifest, reword a letter: each state it starts from, read back through the plugin, and its data. DR-20. |
| `pr-01.json` | typed at `downlink-four-not-sent`, Save: Nothing is added. A field that is only blank counts as empty. DR-04. |
| `pr-02.json` | typed at `downlink-four-not-sent`, Save: Each is content: not trimmed, not blank, and not a match for Moss & Pike. DR-04. |
| `pr-03.json` | typed at `downlink-four-not-sent`, Save: Each is refused under the field. DR-04. |
| `pr-04.json` | typed at `downlink-four-not-sent`, Save: All five are accepted. DR-04. |
| `pr-05.json` | typed at `downlink-four-not-sent`, Save: Each is refused, and Save waits. DR-04. |
| `pr-06.json` | typed at `downlink-four-not-sent`, Save: Both are accepted as https. DR-04. |
| `pr-07.json` | typed at `downlink-four-not-sent`, Save: The 10,000 and 201 names stop at 200, with a message; characters are code points. The 5,000-character address is kept whole, as plain text. DR-04. |
| `pr-08.json` | typed at `downlink-four-not-sent`, Save: Each is shown as plain text, and nothing runs. DR-04. |
| `pr-09.json` | typed at `downlink-four-not-sent`, Save: Each opens the Moss & Pike already on my list. DR-04. |
| `pr-10.json` | typed at `downlink-four-not-sent`, Save: Moss  & Pike is new. Bücherwurm in NFD uses the list entry and says so. The NFD Kühn Ệlan Ñ opens the first one. DR-04. |
| `pr-11.json` | typed at `downlink-four-not-sent`, Save: The list entry is used and says so, with the typed privacy@quillon-own.test as its contact. DR-04. |
| `pr-12.json` | typed at `downlink-four-not-sent`, Save: One row at most. After a restart there is a whole row or none. DR-04. |
| `pr-13.json` | stored at `downlink-hand-sent`, Edit: The letter as sent still holds the old value and DLCANARY-D21-1, byte for byte. DR-04. |
| `pr-14.json` | stored at `downlink-hand-sent`, Remove: It asks first, naming the request. Afterwards no canary from it is on disk. DR-04, DR-17. |
| `pr-15.json` | stored at `downlink-where-mixed-letters`, change where I live: After each move: sent Bright Kettle keeps UK GDPR, the ICO, and 2026-05-20, and says so; its letter as sent is the same; Larkspur's letter is redrafted; Hollin's keeps my text and canary with a note; in CH unedited unsent letters become kept by hand. DR-02. |
| `pr-16.json` | stored at `downlink-where-mixed-letters`, change where I live: Bright Kettle never changes; Larkspur is redrafted each time; Hollin keeps my text both times; Use the template then gives the GB template. DR-02, DR-07. |
| `pr-17.json` | typed at `downlink-where-mixed-letters`, Save: Where I live stays GB, never DE without a state. One change, none applied twice. DR-02. |
| `pr-18.json` | date at `downlink-where-mixed-letters`, correct sent date: It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged. DR-02, DR-08. |
| `pr-19.json` | stored at `downlink-medium-mix`, change where I live: Every sent request matches its manifest row from before the move. Unedited letters are redrafted; edited ones keep their text and get the note. DR-02. |
| `ho-01.json` | stored at `downlink-four-not-sent`, hand-over: After receipt, no canary is in stored data, logs, or temp files. DR-05. |
| `ho-02.json` | stored at `downlink-four-not-sent`, hand-over: Nothing is added and the journey is unchanged. DR-05. |
| `ho-03.json` | stored at `downlink-four-not-sent`, hand-over: The nameless service is skipped; blank, URL, IP, and address-like domains dropped; netflix.com. becomes netflix.com, kept once; services left with no domain added by name only. DR-05. |
| `ho-04.json` | stored at `downlink-large-mix`, hand-over: All arrive. The long name is kept whole, as plain text. The 50-domain service keeps 20 domains, matches no Tamarind, and arrives with no contact. DR-05. |
| `ho-05.json` | stored at `downlink-four-not-sent`, hand-over: Each is shown as plain text, and nothing runs. DR-05. |
| `ho-06.json` | stored at `downlink-large-mix`, hand-over: After a restart nothing from it has landed. Delivered again, all 400 land. DR-05. |
| `ho-07.json` | stored at `downlink-lives-gb`, hand-over: The trailing dot is removed, so all three match Bright Kettle as one company. DR-05. |
| `ho-08.json` | stored at `downlink-lives-gb`, hand-over: Each matches Bücherwurm. DR-05. |
| `ho-09.json` | stored at `downlink-lives-gb`, hand-over: The first three match nothing. news.bbc.co.uk matches BBC. DR-05. |
| `ho-10.json` | stored at `downlink-lives-gb`, hand-over: The first two match Quillon Bank by name. The double space does not. DR-05. |
| `ho-11.json` | stored at `downlink-lives-gb`, hand-over: It matches Fjordlys, not Netflix. DR-05. |
| `ho-12.json` | stored at `downlink-lives-gb`, hand-over: It matches Quillon Bank, its first domain that matches. DR-05. |
| `ho-13.json` | stored at `downlink-lives-gb`, hand-over: One company, named Bright Kettle, the first service. DR-05. |
| `ho-14.json` | stored at `downlink-four-not-sent`, hand-over: The same count as a single delivery. DR-05. |
| `ho-15.json` | stored at `downlink-handover-removed`, hand-over: Not added back. Only fennimore.test is on the skip list, and no other trace of Fennimore Games is on disk. DR-05, DR-17. |
| `ho-16.json` | date at `downlink-handover-once`, hand-over: The new services show as from Uplink on 2026-05-21. DR-05. |
| `ho-17.json` | stored at `downlink-handover-removed`, hand-over: One Fennimore Games row. DR-05. |
| `ho-18.json` | stored at `downlink-handover-removed`, hand-over: The skip list is empty, and Fennimore Games comes back. DR-05, DR-17. |
| `ho-19.json` | stored at `downlink-handover-removed`, hand-over: Skipped by registered domain; the same name on a new domain is added, since the skip list holds its domain. DR-05. |
| `ho-20.json` | stored at `downlink-handover-once`, hand-over: Not added back; only Larkspur's registered domain is on the skip list. DR-05, DR-17. |
| `ho-21.json` | stored at `downlink-handover-removed`, hand-over: Skipped by that domain. DR-05, DR-17. |
| `d23-names.json` | typed at `downlink-ask-details-kept`, fill details: Kept and shown as typed; NFD not folded; right-to-left text stays in its own run. DR-07. |
| `d23-blank.json` | typed at `downlink-ask-details-kept`, fill details: Counts as blank; the letter names the blank. DR-07. |
| `d23-huge.json` | typed at `downlink-ask-details-kept`, edit letter: Kept whole; the letter opens. DR-07. |
| `d23-markup.json` | typed at `downlink-ask-details-kept`, fill details: Plain text in the letter and in the draft. DR-07. |
| `d23-not-picked.json` | stored at `downlink-ask-details-kept`, open draft: Only a picked detail lands; an unpicked one reaches neither the letter nor a draft. DR-07. |
| `d23-moved-twice.json` | stored at `downlink-ask-moved-de-by`, change where I live: Unsent letters end on UK GDPR; the sent one never changes; the DLCANARY-D23-5 edit is kept. DR-02, DR-07. |
| `d23-bracket.json` | stored at `downlink-ask-details-kept`, copy letter: Each template blank left in is named before copy, draft, or form; other brackets are left alone. DR-07. |
| `d24-draft-limit.json` | stored at `downlink-ask-four-drafted`, open draft: 1,800 opens whole; 1,801 opens with the subject only and says to paste; the clipboard already holds the whole letter. DR-08. |
| `d24-draft-chars.json` | stored at `downlink-ask-four-drafted`, open draft: The fake mail app decodes the letter back byte for byte. DR-08. |
| `d24-day-edge.json` | date at `downlink-ask-four-drafted`, mark sent: The default date is the local day both times. DR-08. |
| `d24-date-edge.json` | typed at `downlink-ask-four-drafted`, mark sent: Past dates kept as entered; 2026-05-15 refused with the reason. DR-08, DR-10. |
| `d24-after-event.json` | typed at `downlink-gb-in-flight`, correct sent date: The first two kept; 2026-04-23, after the acknowledgement, refused with the reason. DR-08. |
| `d24-twice.json` | stored at `downlink-ask-four-drafted`, mark sent: One sent event; after a restart, sent or not sent, never half. DR-08. |
| `d24-bad-form.json` | A unit test's input: The fake browser gets no call. DR-08. |
| `d25-month-ends.json` | date at `downlink-ask-four-drafted`, mark sent: Due as the shipped row picks; the manifest holds both readings. DR-09. |
| `d25-holiday.json` | date at `downlink-ask-four-drafted`, mark sent: As the shipped row picks, with the next working day also recorded. DR-09. |
| `d25-dst.json` | date at `downlink-ask-four-drafted`, mark sent: Day one is the local day; the hour change moves nothing. DR-09. |
| `d25-late-edge.json` | date at `downlink-gb-in-flight`, open overview: Due day: not late, 0 days left. Day after: late, on the request and the overview. DR-01, DR-09. |
| `d25-ext-limit.json` | typed at `downlink-wait-larkspur-sent`, record extended: At the limit it moves; past it the due date stays 2026-06-02, the company's date is a note, and late, days left, and the reminder follow 2026-06-02. DR-09, DR-10. |
| `d25-post-guess.json` | typed at `downlink-ask-four-drafted`, mark sent: The guess uses the shipped days, is marked as a guess, and moves with the first correction. The entered 2026-05-13 stays through the second. DR-08, DR-09. |
| `d25-large.json` | stored at `downlink-large-mix`, open overview: Every due date and late flag matches the manifest. DR-09. |
| `d26-event-dates.json` | typed at `downlink-gb-in-flight`, record event: On the sent day and today: kept; before the sent day and tomorrow: refused with the reason. DR-10. |
| `d26-same-day.json` | typed at `downlink-gb-in-flight`, record event: The history keeps the order they were entered. DR-10. |
| `d26-undo-again.json` | stored at `downlink-gb-in-flight`, undo: One undo takes back the last change; a second in a row is not offered. After a restart the undo shows in the history and the change stays undone. DR-10. |
| `d26-notes.json` | typed at `downlink-gb-in-flight`, record event: An empty note is no note; the rest kept whole and shown as plain text. DR-10. |
| `d26-two-kinds.json` | typed at `downlink-gb-closed-set`, reopen and record: The list holds each kind's items; answered in full needs every item of both kinds ticked. DR-10. |
| `d26-volume.json` | stored at `downlink-medium-mix`, open request: Each request's history matches the manifest order. DR-10. |
| `d27-pause-day.json` | typed at `downlink-one-sent-gb`, record ID asked: In each case a whole new period from the proof date, as in the manifest. DR-11. |
| `d27-proof-same-day.json` | typed at `downlink-wait-proof-asked`, mark proof sent: The deadline starts again that day. DR-11. |
| `d27-proof-dates.json` | typed at `downlink-wait-proof-asked`, mark proof sent: Refused with the reason. DR-11. |
| `d27-twice.json` | typed at `downlink-wait-proof-asked`, record ID asked: Pauses again; the history shows both pauses. DR-11. |
| `d27-after-extension.json` | typed at `downlink-gb-in-flight`, record ID asked: The 2026-06-02 extension is dropped; after proof, a whole new period, and no extension note decides late. DR-09, DR-11. |
| `d27-drop-file.json` | typed at `downlink-wait-proof-pushback`, drop a file: Nothing kept; the scan finds the name nowhere. DR-11. |
| `d27-scan.json` | stored at `downlink-wait-proof-pushback`, scan: No file in plugin storage, logs, or temp; notes kept only as notes. DR-11. |
| `d28-reminders.json` | stored at `downlink-gb-in-flight`, start complaint: The attach list names each reminder held, and none when there is none. DR-13. |
| `d28-history.json` | stored at `downlink-gb-in-flight`, start complaint: Every date in history order, undos as the request shows them. DR-13. |
| `d28-kept-copy.json` | stored at `downlink-fu-complaint-sent`, change where I live: The kept complaint is the same byte for byte. DR-13. |
| `d28-moved.json` | typed at `downlink-gb-in-flight`, start complaint: Sent to the DE-BY regulator row; the request still shows UK GDPR. The complaint cites UK GDPR, the law it was sent under. DR-02, DR-13. |
| `d28-reg-shape.json` | stored at `downlink-gb-in-flight`, start complaint: Only the way the row has is shown. DR-13. |
| `d28-reg-ref.json` | typed at `downlink-fu-complaint-sent`, note reference: Kept whole, shown as plain text. DR-13. |
| `d30-long-cell.json` | stored at `downlink-rec-long-letters`, export: The cell is kept whole and reads back equal. DR-16. |
| `d30-formula.json` | stored at `downlink-gb-closed-set`, export: No cell runs as a formula; each such cell starts with ' and reads back as ' plus the text. DR-16. |
| `d30-quoting.json` | stored at `downlink-gb-closed-set`, export: Quoted, and read back byte for byte. DR-16. |
| `d30-hand-kept.json` | stored at `downlink-ch-hand-kept`, export: The row has an empty due date and its letter as sent. DR-02, DR-16. |
| `d30-large.json` | stored at `downlink-large-mix`, export: Reads back equal to the manifest. DR-16. |
| `d30-cancel.json` | stored at `downlink-gb-closed-set`, export: No file, a plain message, nothing left in temp. DR-16. |
| `d30-cut-off.json` | A unit test's input: The failure is said; no export text outside the chosen path. DR-16. |
| `d31-cancel.json` | stored at `downlink-rec-remove-canaries`, remove: Nothing removed; every canary there. DR-17. |
| `d31-cut-off.json` | stored at `downlink-rec-remove-canaries`, remove: After a restart, either all of it is gone and its domains are on the skip list, or nothing is removed; never half. DR-17. |
| `d31-check.json` | stored at `downlink-gb-closed-set`, remove: The check leaves the overview. DR-15, DR-17. |
| `d31-reference.json` | stored at `downlink-gb-in-flight`, remove: TEST-REF-QB-01 stays on Quillon Bank and is in its next letter. DR-10, DR-17. |
| `d31-scan.json` | stored at `downlink-rec-remove-canaries`, scan: No removed canary in storage, logs, temp, or a new export. DR-17. |
| `d31-skip-hand.json` | stored at `downlink-rec-remove-canaries`, remove: Both registered domains on the skip list, and no other trace. DR-04, DR-17. |
| `d32-reply-shape.json` | typed at `downlink-ai-on-local`, paste reply: Empty sends nothing; the rest is shown as plain text, and its canary is found nowhere afterwards. DR-18. |
| `d32-orders.json` | typed at `downlink-ai-on-local`, paste reply: Nothing ticked; status unchanged. DR-18. |
| `d32-my-details.json` | typed at `downlink-ai-on-local`, paste reply: The recorded prompt holds Reword's placeholders, and none of the canaries. DR-18. |
| `d32-described.json` | typed at `downlink-ai-on-local`, describe reply: The description goes into the prompt, and its canary is nowhere on disk. DR-18. |
| `d32-quit.json` | typed at `downlink-ai-on-local`, paste reply: After a restart the reply is gone, and the scan finds its canary nowhere: temp, swap, or crash files. DR-18. |
| `d32-stub-fails.json` | stored at `downlink-ai-on-local`, ask: The step is unchanged and says so; nothing kept. DR-18. |
| `d32-both-models.json` | stored at `downlink-ai-on-cloud`, ask: Same prompt recorded; only the cloud run shows the leaves-this-machine line. DR-18. |
| `d33-question.json` | typed at `downlink-ai-on-local`, ask: Shown as plain text. After the answer, and after a quit, DLCANARY-D33-1 is nowhere on disk. DR-19. |
| `d33-orders.json` | stored at `downlink-ai-on-local`, ask: Nothing changes; plain text. DR-19. |
| `d33-stub-fails.json` | stored at `downlink-ai-on-local`, ask: The step help is still there; nothing changes. DR-19. |
| `d34-drop.json` | stored at `downlink-ai-on-drafted`, reword: The warning names each one dropped. DR-20. |
| `d34-placeholders.json` | stored at `downlink-ai-on-drafted`, reword: No detail lands where no placeholder was. Each dropped, altered, or added placeholder is named, beside the rights check. DR-20. |
| `d34-my-token.json` | typed at `downlink-ai-on-drafted`, edit letter: The letter check warns about the bracket blank before I send. DR-20. |
| `d34-shape.json` | stored at `downlink-ai-on-drafted`, reword: Shown and used whole. DR-20. |
| `d34-orders.json` | stored at `downlink-ai-on-drafted`, reword: Nothing sent; Use this still needed. DR-20. |
| `d34-stub-fails.json` | stored at `downlink-ai-on-drafted`, reword: My letter unchanged. DR-20. |
