# Downlink test data: wait

Flows: Wait
Covers: DR-09, DR-10, DR-11

All three are high risk (evidence, evidence, privacy), so each has input classes and edge-case fixtures. Dates are the `arrival-date` classes below, and notes follow `typed-text` in [formats.md](formats.md#input-classes). Most data starts from `downlink-gb-in-flight` in [shared/states.md](shared/states.md). Every dataset runs with AI off and no model (R-DR-29).

## Rules

The core rules apply, chiefly R-DR-03, and R-DR-08. Wait's own rules are below.

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-75 | Never sent or stored | safety | No Wait screen has a file input; after each proof fixture the canary scan finds no file and no ID-like value in plugin storage | DR-11 | 2026-11-14 |

## Datasets

### DS-DR-25. Waiting for a reply

Covers: DR-09, DR-10, DR-11
Starts from: `downlink-ask-four-drafted`, `downlink-gb-in-flight`, `downlink-wait-larkspur-sent`, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-large-mix`, `downlink-wait-form-acked`, `downlink-wait-past-limit`, `downlink-medium-mix`, `downlink-wait-proof-asked`, `downlink-wait-proof-pushback`, `downlink-wait-post-sent`, `downlink-wait-de-by-weekend-asked`, `downlink-wait-uk-extended-asked`

**Due dates.**

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile; large for load |
| Data | The requests at the late edge, Moss & Pike in five states.<br>• Untouched, refused, waiting on my ID, answered in full, and closed<br>• One post letter with and without an arrival date<br>• UK GDPR day ones 2026-04-16, 2026-04-17, and 2026-04-25<br>• … end on Saturday 2026-05-16, Sunday 2026-05-17, and bank holiday Monday 2026-05-25<br>• … and are due 2026-05-18, 2026-05-18, and 2026-05-25 |
| Manifest | Both readings of each due date, and the one the shipped row picks |
| Checked in | [due](#input-classes) |

**What happened.**

| Field | Value |
| --- | --- |
| Data | Quillon Bank answered in part, with two of six items ticked; Moss & Pike's part answer undone; Hollin & Daughters refused with a `SYNTHETIC:` reason; reference `TEST-REF-QB-01` |
| Markers | `DLCANARY-D25-101` to `-120`, one per event note, in date order; named states take `-121` and up |
| Checked in | [events](#input-classes) |

**Proof of who I am.**

| Field | Value |
| --- | --- |
| Data | Bright Kettle asks for ID on 2026-04-27; proof is sent on 2026-05-04.<br>• A pushback reply follows a too-wide ask<br>• A GDPR request, due date and extension each moved off a Saturday<br>• … asked for ID on 2026-04-27<br>• A UK GDPR request extended to the law's limit, asked for ID 2026-05-13 |
| Markers | `DLCANARY-D25-201` to `-209`, and a dropped file named `DLCANARY-D25-209.png` |
| Never | No ID number and no image of an ID (R-DR-03) |
| Checked in | [proof](#input-classes) |

## Input classes

*Cases.*

DR-09 is high risk (evidence). Data: DS-DR-25. The arrival date is the `arrival-date` classes below.

DR-10 is high risk (evidence). Data: DS-DR-25. Notes follow the `typed-text` classes in [formats.md](formats.md#input-classes).

DR-11 is high risk (privacy). Data: DS-DR-25. The resume rules and undo are `d25-proof-resume` and `d25-proof-undo`.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `arrival-date` | Outside the sent day to today | The day after today; the day before the sent day | Refused, with the reason; the guess stays | DR-09 | |
| `arrival-date` | At the edges | Today; the sent day itself | Kept and no longer marked a guess; the due date counts from it | DR-09 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d25-drop-file` | A file named `DLCANARY-D25-209.png` dropped on the request | Nothing is kept; the scan finds the name nowhere | DR-11 | R-DR-08, R-DR-75 | typed at `downlink-wait-proof-pushback`, drop a file |
| `d25-proof-resume` | GDPR: proof sent 2026-05-03 at `downlink-wait-de-by-weekend-asked`. UK GDPR: proof sent 2026-05-14 at `downlink-wait-uk-extended-asked` | GDPR: the extended due date is 2026-06-19, not 2026-06-22.<br>• That is the unmoved Saturday 2026-06-13 plus six days<br>• The law's limit is also six days later, and the status extended again<br>• UK GDPR: a new month from 2026-05-14, due Monday 2026-06-15<br>• … the extension dropped, and the status extended again | DR-11 | | typed at `downlink-wait-de-by-weekend-asked` or `downlink-wait-uk-extended-asked`, mark proof sent |
| `d25-proof-undo` | Undo the proof after `d25-proof-resume`, with a restart before the undo, after it, or neither | Waiting on my ID again, the deadline paused, and the undo in the history.<br>• Bücherwurm's claim shows Saturday 2026-06-13 again<br>• Larkspur Rail's extension to the law's limit, 2026-07-28, comes back<br>• … with its note that the law allows less | DR-11 | | stored in `downlink-wait-de-by-weekend-asked` or `downlink-wait-uk-extended-asked`, mark proof sent, then undo |
| `d25-post-days-update` | Arrival guessed, or entered as 2026-04-23 × the law row's post days changed in a test copy, seen after a restart | The guess and its due date move with the new days.<br>• They stay marked a guess<br>• An entered date and its due date never move<br>• The letter as sent is unchanged | DR-09 | R-DR-146 | stored in `downlink-wait-post-sent`, restart with changed law data |

## Journey states

On today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-wait-larkspur-sent` | From `downlink-ask-four-drafted`: Larkspur Rail's access sent by form on 2026-03-02, due 2026-04-02, nothing since, so late |
| `downlink-wait-proof-asked` | From `downlink-one-sent-gb`: Bright Kettle asked for ID on 2026-04-27, recorded that day. The deadline is paused |
| `downlink-wait-proof-pushback` | From `downlink-wait-proof-asked`: the ask noted as `SYNTHETIC: asked for a passport scan DLCANARY-D25-201`; the reply saying it goes too far is drafted, not sent |
| `downlink-wait-de-by-sent` | From `downlink-lives-de-by`: Bücherwurm picked; access sent by email on 2026-04-20 |
| `downlink-wait-no-sent` | From `downlink-lives-no`: Fjordlys picked; access sent by email on 2026-04-20 |
| `downlink-wait-form-acked` | From `downlink-ask-four-drafted`: Larkspur Rail's access and erasure letter, with Rhea's details:<br>• sent by form 2026-04-28, due 2026-05-28, 14 days left<br>• acknowledged 2026-04-30 with `TEST-REF-LR-01`, note `DLCANARY-D25-121`<br>• the start for recording extended and correcting dates |
| `downlink-wait-past-limit` | From `downlink-wait-form-acked`: on 2026-05-12 the company claimed more time, to 2026-08-28:<br>• note `DLCANARY-D25-122`<br>• due is the law's limit, 2026-07-28, 75 days left<br>• the company's date shows as a note that the law allows less |
| `downlink-wait-post-sent` | From `downlink-ask-four-drafted`: Hollin & Daughters' access letter saved and sent by post on 2026-04-20. No arrival date, so it is guessed from the UK row's post days |
| `downlink-wait-de-by-weekend-asked` | From `downlink-lives-de-by`: Bücherwurm's access sent by email on 2026-04-16.<br>• Due Saturday 2026-05-16, shown as Monday 2026-05-18<br>• On 2026-04-24 the company claimed more time, to Saturday 2026-06-13, its own date<br>• ID asked on 2026-04-27, note `DLCANARY-D25-123`; the deadline is paused |
| `downlink-wait-uk-extended-asked` | From `downlink-wait-past-limit`: Larkspur Rail asked for ID on 2026-05-13, note `DLCANARY-D25-124`; the deadline is paused |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
