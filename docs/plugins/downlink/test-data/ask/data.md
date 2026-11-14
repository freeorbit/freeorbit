# Downlink test data: ask, datasets

### DS-DR-23. Kinds and the letter

Covers: DR-06, DR-07
Starts from: `downlink-four-not-sent`, `downlink-gb-in-flight`, `downlink-gb-closed-set`, `downlink-ask-details-kept`, `downlink-ask-moved-de-by`, `downlink-ch-hand-kept`, `downlink-ask-hand-edited`, `downlink-ch-hand-kept-empty`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk`; `p-out` for the hand-kept letter |
| Data | Bright Kettle asked for access, then access and erasure, then a correction of `SYNTHETIC: DLCANARY-D23-1`. Details: `Rhea Marlow`, `rhea.marlow+shop@example.com`, `TEST-RM-0417`, and the `sh-names` variants |
| Markers | `DLCANARY-D23-1` to `-8`, in correction text, letter edits, and my details |
| Checked in | [choose.md](checks.md), [letter.md](checks.md) |

It holds every kind, one letter for several kinds, and the same details offered to a second company. A passing run shows the shipped template filled in, my details kept per company, and unsent letters redrafted after a move.

### DS-DR-24. Send and mark sent

Covers: DR-08
Starts from: `downlink-ask-four-drafted`, `downlink-gb-in-flight`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk` |
| Data | One letter per way:<br>• Bright Kettle by email, Larkspur Rail by form, Hollin & Daughters by post<br>• Quillon Bank with all three<br>• Moss & Pike's letter padded with `sh-names` text past the draft limit, for pasting |
| Stand-ins | Fake mail app, browser, save dialog, and clipboard (R-DR-18, R-DR-70) |
| Today | `2026-05-14`, `Europe/Berlin`, also run at 23:30 and 00:30 local (R-DR-60) |
| Markers | `DLCANARY-D24-1` to `-5`, one per letter as sent |
| Checked in | [send.md](checks.md) |

A passing run shows only each company's ways, nothing sent by the plugin, and the sent date and letter kept as they were.

## Journey states

On today `2026-05-14`, `Europe/Berlin`. The shared states are in [shared/states.md](../shared/states.md).

| State | What is already done |
| --- | --- |
| `downlink-ask-four-drafted` | From `downlink-four-not-sent`: Quillon Bank picked too. Each of the five has an access letter drafted with Rhea's details. Nothing sent |
| `downlink-ask-details-kept` | From `downlink-one-sent-gb`: Rhea's name, `rhea.marlow+shop@example.com`, and `TEST-RM-0417` kept for Bright Kettle. Larkspur Rail's access letter is open, its details blank |
| `downlink-ask-moved-de-by` | From `downlink-one-sent-gb`: the other three companies' letters drafted, Larkspur Rail's with an edit carrying `DLCANARY-D23-5`. Then where I live changed to DE, `DE-BY` |
| `downlink-ask-hand-edited` | From `downlink-ask-four-drafted`:<br>• Bright Kettle's letter asks for access and a correction of `SYNTHETIC: DLCANARY-D23-7`<br>• then edited by hand with a line carrying `DLCANARY-D23-8`<br>• Rhea's details filled; not sent; the template note and Use the template show |
