# Downlink test data: follow up

Flows: Follow up
Covers: DR-12, DR-13, DR-14, DR-15

DR-12 and DR-13 are high risk (evidence). DR-13 has input classes and edge-case fixtures; DR-12 has a fixture for its two high-risk lines. DR-14 and DR-15 have no Risk line: datasets and rules only. Data starts from `downlink-gb-in-flight` and `downlink-gb-closed-set` in [shared/states.md](shared/states.md). Every dataset runs with AI off and no model (R-DR-29).

## Rules

The core rules apply, chiefly R-DR-06, R-DR-14, R-DR-18, R-DR-19, R-DR-34, and R-DR-146. Follow up has no rules of its own.

## Datasets

### DS-DR-28. Reminders, complaints, and closing

Covers: DR-12, DR-13, DR-14, DR-15
Starts from: `downlink-gb-in-flight`, `downlink-fu-reminded-day14`, `downlink-fu-complaint-sent`, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-ch-hand-kept`, `downlink-gb-closed-set`, `downlink-fu-erasure-answered`, `downlink-fu-closed-full-note`, `downlink-fu-de-by-part-reminded`, `downlink-fu-pl-late`

**Reminders and complaints.**

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk`; `p-eu`, `p-eea`, and `p-out` for the regulator rows |
| Data | Reminders to Bright Kettle (late) and Quillon Bank (part answer).<br>• Complaints about Bright Kettle, Hollin & Daughters, and Quillon Bank<br>• Regulator reference `TEST-REG-0001`<br>• Moves to `DE-BY` and to CH for `d28-move`<br>• Bücherwurm's GDPR part answer and reminder<br>• A test law row whose regulator takes complaints in its own language only<br>• The same row without that mark (R-DR-146) |
| Stand-ins | Fake mail app, browser, and clipboard; regulator pages: only the shipped rows' pages (R-DR-19) |
| Markers | `DLCANARY-D28-1` and up, in reminder and complaint edits |
| Checked in | [remind](#input-classes), [complain](#input-classes) |

**Close and check again.**

| Field | Value |
| --- | --- |
| Data | Netflix's check due today; Tamarind Outfitters' check on 2026-08-03; Ostrava Lamps given up while sent; Fjordlys' erasure closed done today for the default check date |
| Markers | `DLCANARY-D28-101` to `-120` in generated close notes; named states take `-121` and up |
| Checked in | [close](#input-classes) |

A passing run shows reminders and complaints filled from the history, nothing sent, closed requests out of the counts, and the check due only from its date.

## Input classes

*Cases.*

DR-12 is high risk (evidence) on two lines. Data: DS-DR-28. Its fixture is `d28-kept-as-sent`.

DR-13 is high risk (evidence). Data: DS-DR-28. The complaint's text has the `letter-text` classes and its regulator the `regulator-row` classes, in [formats.md](formats.md#input-classes).

DR-14 and DR-15 have no Risk line, so they have no edge-case fixtures. Data: DS-DR-28.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `regulator-reference` | Empty | nothing noted | Allowed; the complaint stays sent | DR-13 | |
| `regulator-reference` | Long | 500 characters, `TEST-REG-` then a canary | Kept whole | DR-13 | R-DR-14 |
| `regulator-reference` | Markup and controls | `<b>`, U+202E, a `javascript:` link | Shown as plain text, kept as typed | DR-13 | R-DR-58 |
| `regulator-reply-note` | Outside text | markup, bidi controls, a `javascript:` link, `SYNTHETIC:` text with `DLCANARY-D28-n` | Shown as plain text, in history order | DR-13 | R-DR-04, R-DR-58 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d28-move` | Move to `DE-BY` or to CH before starting the complaint | The new place's regulator, or for CH a blank regulator named before sending; the complaint cites UK GDPR | DR-02, DR-13 | R-DR-34 | typed at `downlink-gb-in-flight`, change where I live |
| `d28-kept-as-sent` | Bright Kettle's reminder or Hollin & Daughters' complaint, marked sent with a `DLCANARY-D28-` edit.<br>• Then: edit it again, or start a second reminder by hand<br>• Or: move to `DE-BY`, or restart | Each letter as sent stays byte for byte as marked, with its date and canary.<br>• The complaint keeps the ICO as its regulator | DR-12, DR-13 | | stored in `downlink-fu-reminded-day14` or `downlink-fu-complaint-sent`, then edit, move, or restart |

## Journey states

On today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-fu-reminded-day14` | From `downlink-gb-in-flight`:<br>• a reminder to Bright Kettle sent on 2026-04-30<br>• … so today is day 14 of the UK GDPR's 30<br>• a reminder to Quillon Bank naming its four missing items, sent 2026-05-01<br>• … so today is day 13 for Quillon Bank |
| `downlink-fu-complaint-sent` | From `downlink-gb-in-flight`: a complaint about Hollin & Daughters sent to the ICO on 2026-05-06, reference `TEST-REG-0001` |
| `downlink-fu-erasure-answered` | From `downlink-gb-in-flight`: Fjordlys picked; an erasure sent by email on 2026-04-01 and answered in full on 2026-05-12, not closed |
| `downlink-fu-closed-full-note` | From `downlink-gb-closed-set`: Tamarind Outfitters answered in full on 2026-02-01:<br>• every access item and the erasure ticked, note `SYNTHETIC: copy, purposes, and deletion confirmed DLCANARY-D28-121`<br>• closed done 2026-02-03, check 2026-08-03, 81 days ahead<br>• Netflix (check due today) and Ostrava Lamps (given up) closed beside it |
| `downlink-fu-de-by-part-reminded` | From `downlink-wait-de-by-sent`: Bücherwurm answered in part on 2026-04-28.<br>• Three of six access items ticked<br>• A reminder naming the three missing items and the due date, 2026-05-20<br>• … sent on 2026-04-30 with an edit carrying `DLCANARY-D28-122`<br>• Today is the 14th day after it, under the GDPR's 14 |
| `downlink-fu-pl-late` | As `downlink-gb-in-flight`, for `p-eu` living in Poland under the GDPR.<br>• Bright Kettle late 34 days, its complaint to UODO<br>• UODO takes complaints in Polish only (D-DR-080) |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
