# Deep screen review, 2026-11-15

The deep screen run at chunk 38j's end, after four deferrals since `86afb78`: 272 screens, Default, Narrow, and Stress; 233 read by blind screen readers, 25 unchanged, 14 frames waiting on 37a to 37d or a hover. Ken chose to record the flags and fix them in a chunk of their own (Q-115). The run was not accepted, so the next run lists these screens again.

None of the flags comes from 38j's change. The main session read in full: gm-prepare-imap, gm-prepare-imap-refused, gm-prepare-imap-connected, gm-move-connect, gm-move-connect-refused, gmail-imap-connected, gmail-move-mail-copied, and gmail-notify-ready. Every other line is a reader's, not yet confirmed.

## Kinds

- **No keychain in screen runs.** A state saved signed in shows as disconnected or "Connect to your new mailbox first": gmail-imap-connected, gmail-imap-disconnected, the gmail-notify states, gmail-watch-ready. Confirmed on gmail-imap-connected and gmail-notify-ready.
- **Reach on the wrong step or row.** The state may be right, but the picture opens another step (Size of the job, Mail) or another row.
- **Copy and layout drift from the frame.** Wording, a control's placement, a pill's state.
- **Faults.** Content cut, wrapped, or covered. Confirmed: the Tell message box is about two lines tall, and a left-out folder row's count and status sit off their columns.

## Flags, as the readers gave them

- gmail-watch-stopped: differs: looks identical to gmail-watch-decided, no sign watching stopped (unsure)
- gmail-assess-summary: differs (unsure): no Spam/Trash/Drafts listed
- gmail-imap-refused: differs (unsure): no refusal message
- gmail-imap-connected: differs: shows Disconnected, no folders
- gmail-imap-scanned: differs (unsure): shows Accounts checklist
- gmail-imap-disconnected: differs: same as connected
- gmail-forward-on / -nocopy / -off / -imap: Mail panel open, not Forward step
- gmail-forward-proton: unsure Mail open
- gmail-filters-listed / -marked: Mail panel open, not Filters
- gmail-notify-copy-skipped: Connect first box shown though Move done; Send to 0 faint; message box 2 lines
- gmail-provider-list-open: Size of job open, not provider list
- gmail-provider-pick-dropped: Size of job open (unsure)
- gmail-provider-repicked / gmail-setup-address-set / gmail-setup-file-address-set: address clipped in Set up rail item; Size of job open
- gmail-updates-own-guides: Netflix shows plain guide (unsure selection); stress clips Sources row
- gmail-updates-catalog-v2: guide box cut after Your steps (scrolls)
- gmail-updates-downlink-sent: identical to downlink-on
- gmail-discover-paused: narrow: content past right edge, Export cut
- gmail-discover-scanned: only checklist explanation visible (unsure)
- gmail-ask-providers: assistant panel closed (unsure)
- gmail-ask-why: narrow: sparkle button floats over list; wide buttons touch
- gmail-move-imap-copied: Spam/Trash rows misaligned in folder table
- gmail-forward-ready: Mail panel open not Forward; long folder name ellipsis against count
- gm-overview-running: paused not running
- gm-overview-waiting: Move block lacks code text/buttons
- gm-prepare: Set up rail "Waiting on you" vs frame (unsure)
- gm-prepare-setup-refused: you@ field danger border vs frame neutral
- gm-prepare-imap: Allow and connect dimmed vs accent in frame
- gm-move-connect: Allow dimmed vs accent; "may want" vs "wants"
- gm-move-connect-refused: red password border vs neutral; wording
- gm-move-imap-ready: no time estimate; stress "Receipts, new" wraps, cut
- gm-move-check-imap: earlier state than frame (Reach)
- gm-move-contacts / gm-move-calendar: Skip link placed left vs right; rail states differ
- gmail-ask-guides / -notify / -providers-no-model: assistant panel closed (Reach?)
- gmail-ask-notify / gmail-notify-ready / gmail-notify-twelve-picked / gm-accounts-tell* : Message box ~1.5-2 lines tall, text cut
- gmail-ask-why-no-model: narrow-stress icon over To do; buttons touch
- gmail-scan-complete: shows checklist (Reach?)
- gmail-notify-ready / -told-none / -picked / -all-sent / gmail-notify-copy-skipped: "Connect to your new mailbox first" though Move done
- gmail-assessed: unsure
- gm-prepare-imap-refused: red border; sample not bold
- gm-prepare-imap-connected: still "Reading Gmail…" (timing); extra Takeout box
- gm-move-imap-contacts: not connected (state)
- gm-move: paused vs copying; flat list; narrow name cut
- gm-move-forward / -forward-on / -filters / -filters-none: pill Checked vs In progress; stress filter box clips Show all
- gmail-setup-own-domain-set / -ines-set: narrow email past card edge; Size of job open
- gmail-move-choosing: connect form not folder list
- gmail-move-label-dropped / -mail-copied / -skipped-both: left-out rows count/status misaligned; narrow name cut
- gmail-move-all-copied: Skip contacts looks like text
- gmail-notify-some-failed / gm-accounts-tell-sent: narrow Result column squeezed
- gmail-notify-all-sent: pick form shown after send; Finish cut
- gmail-notify-imap: no Takeout note; empty-list text no padding
- gmail-watch-ready / -stopped: not signed in / same as decided
- gmail-retire-delete-warned: delete not selected (Reach)
- gmail-copy-running-live: Start copying at foot (unsure)
- dr-overview-start: text differs from frame
- app-settings-ai-*: Where it runs plain text vs dropdown; extra sections; narrow assistant button over content
- app-restore-done: stress date wraps
- app-handover-sent: About text differs
- gm-accounts: Reorder button vs icon; stress guide box gap
- gm-accounts-tell-confirm / gm-confirm-remove-service: narrow dialog repeated (joining?)
- gm-accounts-added / -send: scrolled; add field clipped
- gm-finish / -retire-waiting / -done: Watch status text; missing notes
- gm-accounts-no-guide / -task-gap / -other-emails / -unsubscribe / -help-hidden / -own-guide / -edit-guide / -reorder: various drift; edit-guide Remove label floats; reorder menu Unsorted cut/missing
- gm-ai-*: Ask about these providers overlaps note box; narrow panel footers cut; SUGGESTED list
- gm-accounts-ai / -ai-find: lines cut behind Ask input
- gm-ai-tool-ask / gm-ai-reply / gm-confirm-replace-guide / gm-accounts-ai-why: wording/style drift
- gmail-updates-midway: stress guide box clipped
- dr-overview: extra space; dr-prepare*: focus ring, state; dr-prepare-companies*: known D-DR-049
- downlink-ai-on-drafted: narrow assistant button covers Ask; email cut
- gmail-imap-connected (read myself): shows Disconnected — screen run has no keychain secret; not from 38j
- downlink-ai-on-no-model / -letter: narrow sparkle overlaps Ask; wide card clipped; no panel (Reach?)
- downlink-ask-details-kept / -moved-de-by / -wait-larkspur-sent: wrong selection/state (Reach)
- downlink-one-sent-gb: letter not visible (unsure)
- downlink-large-mix: narrow too tall to read
- downlink-gb-closed-set: filter All open hides closed rows (Reach)
- downlink-overview-ladder: narrow-stress May wraps
- downlink-overview-ties: wide cards cut at bottom
- downlink-overview-went-late: shows 14 May not late (Reach/today)
- downlink-de-by-sent / -hand-sent / -where-mixed-letters / -handover-once / -handover-removed: wrong selection (Reach)
- dr-prepare-add: email danger border; example text
- dr-requests-ask: Correct box unticked; Export missing; help wording
- dr-requests-letter / -offer / -by-hand: line under letter missing; narrow placeholder cut
- dr-requests-letter-moved: due colour purple vs amber
- dr-requests-dates: date fields short
- dr-requests-answered / -id-reply / -extended / -reminder: text drift; footer cuts mark buttons; reminder box overlaps Copy row
- dr-requests-complaint: Use template dimmed; regulator rows overlapped by Copy buttons
- dr-requests-reply-ai / -rights-ai / -letter-ai: wide-stress lists cut; Progress squashed colliding with Close; narrow assistant covers panel
- downlink-list-v2-arrived: Ostrava no status/buttons (unsure)
- downlink-fu-reminded-day14 / downlink-rec-long-letters: regulator checklist overlapped by Copy/Open/Save buttons; narrow letter last line clipped
- downlink-fu-complaint-sent / -erasure-answered / -rec-remove-canaries / -ai-off-no-model: wrong selection/state (Reach)
- downlink-ai-on-local / -cloud: narrow second sparkle button and stray icon at right edge

## What became of the drift

The 23 frame-or-app pairs were checked against their acceptance lines by the main session and filed as open questions, Q-116 to Q-130, under the chunk that next touches each screen or with a revisit trigger, as Ken chose on 2026-11-15. None was decided in 38p.

## 38p

Chunk 38p fixed the faults it could confirm, corrected the Reaches and rows, and moved the kit to v0.76.2 for the narrow pictures. A second deep run, read in full, found three more, fixed in 38p, and two left as Q-131.
