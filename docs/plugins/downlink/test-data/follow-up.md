# Downlink test data: follow up

Flows: Follow up
Covers: DR-12, DR-13, DR-14, DR-15

DR-13 is high risk (evidence) and has input classes and edge-case fixtures. DR-12, DR-14, and DR-15 have no Risk line: datasets and rules only. Data starts from `downlink-gb-in-flight` and `downlink-gb-closed-set` in [shared/states.md](shared/states.md). Every dataset runs with AI off and no model (R-DR-29).

## Rules

The core rules apply, chiefly R-DR-06, R-DR-14, R-DR-18, R-DR-19, R-DR-25, R-DR-27, R-DR-34, and R-DR-36. R-DR-76 to R-DR-78 and R-DR-146 to R-DR-148 are accepted.

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-76 | Evidence and citations | craft | Reminder and complaint checks assert each date and missing item by value from the request's history, never from the template | DR-12, DR-13 | 2026-11-14 |
| R-DR-77 | Evidence and citations | craft | Complaint fixtures cover each mix of letters the plugin holds (request, reminders) and items I keep (reply), and assert which list each lands on | DR-13 | 2026-11-14 |
| R-DR-78 | Time | craft | Check-date fixtures close an erasure on 2026-05-14 and expect 2026-11-14 by default; one check falls on today and one on tomorrow, and only today's is due | DR-15 | 2026-11-14 |
| R-DR-146 | Shipping | craft | A `regulator-row` class test loads a test copy of a law row in place of the shipped rows, and never writes it into them | DR-13 | 2026-11-14 |
| R-DR-147 | Input shape | craft | The regulator reference and reply notes have no length limit; they are tested at 500 characters and expected whole | DR-13 | 2026-11-14 |
| R-DR-148 | State | craft | Move fixtures change where I live before a complaint starts.<br>• And after it is marked sent<br>• To a covered place, and to an uncovered country | DR-02, DR-13 | 2026-11-14 |

## Datasets

### DS-DR-28. Reminders and complaints

Covers: DR-12, DR-13
Starts from: `downlink-gb-in-flight`, `downlink-fu-reminded-day14`, `downlink-fu-complaint-sent`, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-ch-hand-kept`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk`; `p-eu`, `p-eea`, and `p-out` for the regulator rows |
| Data | Reminders to Bright Kettle (late) and Quillon Bank (part answer).<br>• Complaints about Bright Kettle, Hollin & Daughters, and Quillon Bank<br>• Regulator reference `TEST-REG-0001`<br>• Moves to `DE-BY` and to CH for `d28-move` |
| Stand-ins | Fake mail app, browser, and clipboard; regulator pages: only the shipped rows' pages (R-DR-19) |
| Markers | `DLCANARY-D28-1` and up, in reminder and complaint edits |
| Checked in | [remind](#input-classes), [complain](#input-classes) |

### DS-DR-29. Close and check again

Covers: DR-14, DR-15
Starts from: `downlink-gb-closed-set`, `downlink-fu-erasure-answered`, `downlink-fu-closed-full-note`

| Field | Value |
| --- | --- |
| Data | Netflix's check due today; Tamarind Outfitters' check on 2026-08-03; Ostrava Lamps given up while sent; Fjordlys' erasure closed done today for the default check date |
| Markers | `DLCANARY-D29-1` to `-20` in generated close notes; named states take `-21` and up |
| Checked in | [close](#input-classes) |

A passing run shows reminders and complaints filled from the history, nothing sent, closed requests out of the counts, and the check due only from its date.

## Input classes

*Cases.*

DR-12 has no Risk line, so it has no edge-case fixtures. Data: DS-DR-28.

DR-13 is high risk (evidence). Data: DS-DR-28. The complaint's text has the `letter-text` classes and its regulator the `regulator-row` classes, in [formats.md](formats.md#input-classes).

DR-14 and DR-15 have no Risk line, so they have no edge-case fixtures. Data: DS-DR-29.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `regulator-reference` | Empty | nothing noted | Allowed; the complaint stays sent | DR-13 | |
| `regulator-reference` | Long | 500 characters, `TEST-REG-` then a canary | Kept whole | DR-13 | R-DR-14, R-DR-147 |
| `regulator-reference` | Markup and controls | `<b>`, U+202E, a `javascript:` link | Shown as plain text, kept as typed | DR-13 | R-DR-58 |
| `regulator-reply-note` | Outside text | markup, bidi controls, a `javascript:` link, `SYNTHETIC:` text with `DLCANARY-D28-n` | Shown as plain text, in history order | DR-13 | R-DR-04, R-DR-58, R-DR-147 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d28-attach` | On Bright Kettle, pairwise: reminders held none, one, or three × reply none, in part, or refused × history of 3 events, or 40 with undos and canary notes | The attach list names the request and each reminder as held, and the reply as mine; every date by value, in history order; undos shown as the request shows them | DR-13 | R-DR-74, R-DR-76, R-DR-77 | stored in `downlink-gb-in-flight`, start complaint |
| `d28-move` | Move to `DE-BY` or to CH × before starting the complaint, or after marking it sent | Before: the new place's regulator, or for CH a blank regulator named before sending; the complaint cites UK GDPR. After: the kept complaint is byte for byte the same | DR-02, DR-13 | R-DR-25, R-DR-34, R-DR-148 | typed at `downlink-gb-in-flight` or `downlink-fu-complaint-sent`, change where I live |

## Journey states

On today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-fu-reminded-day14` | From `downlink-gb-in-flight`:<br>• a reminder to Bright Kettle sent on 2026-04-30, so today is day 14<br>• a reminder to Quillon Bank naming its four missing items, sent 2026-05-01<br>• … so today is day 13 for Quillon Bank |
| `downlink-fu-complaint-sent` | From `downlink-gb-in-flight`: a complaint about Hollin & Daughters sent to the ICO on 2026-05-06, reference `TEST-REG-0001` |
| `downlink-fu-erasure-answered` | From `downlink-gb-in-flight`: Fjordlys picked; an erasure sent by email on 2026-04-01 and answered in full on 2026-05-12, not closed |
| `downlink-fu-closed-full-note` | From `downlink-gb-closed-set`: Tamarind Outfitters answered in full on 2026-02-01:<br>• every access item and the erasure ticked, note `SYNTHETIC: copy, purposes, and deletion confirmed DLCANARY-D29-21`<br>• closed done 2026-02-03, check 2026-08-03, 81 days ahead<br>• Netflix (check due today) and Ostrava Lamps (given up) closed beside it |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
