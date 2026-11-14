# Downlink test data: ask

Flows: Ask
Covers: DR-06, DR-07, DR-08

DR-07 (privacy) and DR-08 (irreversible) are high risk, so they have edge-case fixtures. DR-06 has no Risk line: datasets and rules only. Every dataset here runs with AI off and no model, and the assistant stub records zero calls (R-DR-29).

The format classes Ask relies on are in [formats.md](formats.md).

## Rules

The core rules apply, chiefly R-DR-04, R-DR-06, R-DR-18, R-DR-19, R-DR-34, R-DR-36, R-DR-41, R-DR-50, and R-DR-60. Ask's own rules are below.

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-69 | Input shape | craft | The 1,800-character draft limit is measured on the whole encoded `mailto:` URI; fixtures sit at 1,800 and 1,801, also with non-ASCII text, so encoded and typed lengths differ | DR-08 | 2026-11-14 |
| R-DR-70 | Stand-ins | craft | The clipboard is a fake that records its text; an over-long draft asserts the whole letter is on it before the draft opens | DR-08 | 2026-11-14 |
| R-DR-71 | State | craft | Kind-limit fixtures make a second request of a kind while the first is open, closed done, and closed given up; only the open one blocks | DR-06 | 2026-11-14 |
| R-DR-128 | Input shape | product | A detail I give for a letter is blank when it holds only white space.<br>• As DR-04 defines blank: the no-break space and other Unicode white space<br>• Zero-width marks are not blank | DR-07 | 2026-11-14 |

## Datasets

### DS-DR-23. Kinds and the letter

Covers: DR-06, DR-07
Starts from: `downlink-four-not-sent`, `downlink-gb-in-flight`, `downlink-gb-closed-set`, `downlink-ask-details-kept`, `downlink-ask-moved-de-by`, `downlink-ch-hand-kept`, `downlink-ask-hand-edited`, `downlink-ch-hand-kept-empty`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk`; `p-out` for the hand-kept letter |
| Data | Bright Kettle asked for access, then access and erasure, then a correction of `SYNTHETIC: DLCANARY-D23-1`. Details: `Rhea Marlow`, `rhea.marlow+shop@example.com`, `TEST-RM-0417`, and the `sh-names` variants |
| Markers | `DLCANARY-D23-1` to `-8`, in correction text, letter edits, and my details |
| Checked in | [choose](#input-classes), [letter](#input-classes) |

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
| Checked in | [send](#input-classes) |

A passing run shows only each company's ways, nothing sent by the plugin, and the sent date and letter kept as they were.

## Input classes

*Cases.* DR-06 has no Risk line, so it has no edge-case fixtures. Data: DS-DR-23.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `my-details` | Any script | Each `sh-names` variant: NFC and NFD accents, non-Latin, right-to-left | Kept and shown as typed; NFD not folded; right-to-left text keeps its own run | DR-07 | R-DR-11, R-DR-50 |
| `my-details` | Blank only | Empty; spaces; a tab; U+00A0; U+3000 | Counts as blank; the letter names it; I can go on | DR-07 | R-DR-128 |
| `my-details` | Very long | An account of 5,000 characters | Kept whole; the letter opens | DR-07 | R-DR-50 |
| `my-details` | Markup and links | A reference with `<b>`, a U+202E bidi override, and a `javascript:` link | Plain text in the letter and the draft | DR-07 | R-DR-58 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d23-not-picked` | Larkspur Rail's letter with each detail picked, or none | Only a picked detail lands; an unpicked one reaches neither the letter nor a draft | DR-07 | R-DR-68 | stored in `downlink-ask-details-kept`, open draft |
| `d23-moved-twice` | From `DE-BY`: back to GB, or on to `CH`; Larkspur Rail's letter edited with `DLCANARY-D23-5`, the others unedited | Unedited unsent letters end on UK GDPR.<br>• Under `CH` they become kept by hand, with no due date<br>• The edited one keeps its text and canary, with a note to check it<br>• Under `CH` it also becomes kept by hand<br>• Bright Kettle's sent letter never changes | DR-02, DR-07 | R-DR-88 | stored in `downlink-ask-moved-de-by`, change where I live |
| `d24-after-event` | Moss & Pike's sent date corrected to 2026-04-19, 2026-04-22, and 2026-04-23 | The first two kept; 2026-04-23, after the acknowledgement, refused with the reason | DR-08, DR-10 | R-DR-34 | typed at `downlink-gb-in-flight`, correct sent date |
| `d24-twice` | Mark sent twice, or quit between the dialog and its save | One sent event; after a restart, sent or not sent, never half | DR-08 | R-DR-22 | stored in `downlink-ask-four-drafted`, mark sent |

## Journey states

On today `2026-05-14`, `Europe/Berlin`. The shared states are in [shared/states.md](shared/states.md).

| State | What is already done |
| --- | --- |
| `downlink-ask-four-drafted` | From `downlink-four-not-sent`: Quillon Bank picked too. Each of the five has an access letter drafted with Rhea's details. Nothing sent |
| `downlink-ask-details-kept` | From `downlink-one-sent-gb`: Rhea's name, `rhea.marlow+shop@example.com`, and `TEST-RM-0417` kept for Bright Kettle. Larkspur Rail's access letter is open, its details blank |
| `downlink-ask-moved-de-by` | From `downlink-one-sent-gb`: the other three companies' letters drafted, Larkspur Rail's with an edit carrying `DLCANARY-D23-5`. Then where I live changed to DE, `DE-BY` |
| `downlink-ask-hand-edited` | From `downlink-ask-four-drafted`:<br>• Bright Kettle's letter asks for access and a correction of `SYNTHETIC: DLCANARY-D23-7`<br>• then edited by hand with a line carrying `DLCANARY-D23-8`<br>• Rhea's details filled; not sent; the template note and Use the template show |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
