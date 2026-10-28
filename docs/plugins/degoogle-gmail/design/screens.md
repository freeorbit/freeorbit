# De-Google Gmail screens

Frames in the `degoogle-gmail` section of [docs/design/Dealphabet.free](../../../design/Dealphabet.free), drawn to the [design direction](../../../design/direction.md). Each one is 1280 by 800, with the app shell on the left and De-Google Gmail highlighted. AI is off unless the frame name ends in `-ai`. See [the Lunacy project](../../../design/lunacy.md). PNG and SVG copies are in [docs/design/review/degoogle-gmail](../../../design/review/degoogle-gmail).

The plugin opens on an overview of four parts (Prepare, Move, Accounts, Finish). Each part opens as a full page with a breadcrumb back. Prepare, Move, and Finish list their steps on the left, with the open step on the right. Accounts is a list-detail with tabs for the checklist, the scan, and telling contacts.

| Frame | Stories | What it shows |
| --- | --- | --- |
| `gm-overview` | APP-10, GM-01 | Nothing started. Prepare is the suggested next part. Its first step is Bring in your Takeout. Accounts says it needs a Takeout archive. Move, Accounts, and Finish each say what they need and link to it, and can still be opened. The Prepare and Accounts lines were redrawn 2026-10-28. |
| `gm-overview-running` | GM-07, GM-13 | Prepare done: the Takeout was read, read-only. Mail copying at 62%. The job shows on the Move block, in the summary strip, and in the shell Activity box. Accounts is the suggested next part, because the scan can run while mail copies. The Prepare lines were redrawn 2026-10-28. |
| `gm-overview-waiting` | GM-07, GM-11, GM-18 | Prepare done, the same Takeout line. Move is waiting on the user (the forwarding code) and has a failed folder. Move is the suggested next part. Accounts shows 90 of 142 services handled. The Prepare lines were redrawn 2026-10-28. |
| `gm-prepare` | GM-01, GM-02, GM-03, GM-04 | Choose a provider open. One row per provider: a radio, the name, what it is often chosen for, then privacy, price, own domain, encryption, and storage. Nothing is scored or sorted for the user. The list scrolls, so a provider added later is another row. Proton Mail is selected, and nothing is saved until "Use Proton Mail". Bring in your Takeout is done and read-only, and offers Forget this archive. Size of the job says the counts are a snapshot. Redrawn 2026-10-28. |
| `gm-move` | GM-07, GM-08, GM-09 | Mail open, copying. Folder rows show copied, copying, failed with Retry, and excluded with Include. Pause. The other steps sit in the list with their status. |
| `gm-accounts` | GM-14, GM-15, GM-16, GM-17, GM-18 | The checklist. Counts per status, filters, the suggested order, and groups by category. The selected service shows why it was found, where to change the email, the steps, and the five statuses. One row has no guide yet. |
| `gm-finish` | GM-21, GM-22, GM-23 | Retire open. Takeout is done. Keep dormant (selected) or delete the mailbox. The watch step shows 2 new services to review. |
| `gm-confirm-retire` | GM-23 | Dialog over Finish. What stays in the Google account and what is kept. Keep Gmail dormant, or Continue to Google (the user deletes on Google's own page). |
| `gm-prepare-ai` | GM-05 | The same list, with one "Ask about these providers" button above it. The panel is open: the user sent "Compare Proton Mail and Tuta", the answer uses the rows on screen, and suggested prompts sit above the text box. No Explain on the rows. The list and the pick are not changed. Redrawn 2026-10-28. |
| `gm-accounts-ai` | GM-28, GM-29 | The checklist with "Explain why it was flagged" and "Explain these steps", and the panel open. The category and status are not changed. |

Not drawn as their own step yet. Each sits in a step list or a tab on the frames above and gets its own frame if the review asks for one:

- Setup guide and the new address (GM-06), check the move (GM-10), forwarding (GM-11), and filters and labels (GM-12).
- The scan tab (GM-13), telling contacts and the send confirmation (GM-19, GM-20), and the notification draft (GM-30).
- The new-service proposals (GM-21) and the Takeout steps (GM-22).
- Advanced mode (GM-24, GM-26, GM-27). These show as extra actions on the step they belong to. GM-25 was removed.
