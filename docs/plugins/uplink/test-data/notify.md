# Uplink test data: notify contacts

Flows: Notify contacts
Covers: GM-19, GM-20

Choosing who to tell, editing the template, and sending from the new address, or copying the message out where the app cannot send, all with AI off and no model. DS-GM-36 is also the base of DS-GM-24's GM-30 states, through `gmail-notify-ready`.

## Rules

The shared rules are in [core.md](core.md), [formats.md](formats.md), and [shared/rules.md](shared/rules.md).

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-139 | Never sent or stored | safety | No delivered message's headers or body show another recipient's address or name | GM-20 | 2026-11-13 |
| R-GM-140 | Never sent or stored | safety | The send stand-in logs no connection before Confirm, and none after Cancel | GM-20 | 2026-11-13 |
| R-GM-143 | Input shape | safety | Sent mail follows RFC 5322 with RFC 2047 subjects; a typed CR or LF never makes a new header, and a line longer than 998 octets arrives intact | GM-20 | 2026-11-13 |
| R-GM-144 | Data markers | craft | Each DS-GM-36 card's note holds `DLPH-D36-CANARY-CONTACT-<n>`; it is in no sent message and no request | GM-19, GM-20, GM-30 | 2026-11-13 |
| R-GM-215 | Stand-ins | craft | Some SMTP stand-in refusal texts hold the sign-in canary, HTML, or a `javascript:` link.<br>• A run shows the app removes the canary<br>• It shows the rest as plain text | GM-20 | 2026-11-14 |
| R-GM-216 | Trust | safety | Contact names, card notes, and SMTP reply texts are outside text.<br>• They are shown as plain text<br>• Nothing in them runs or opens | GM-19, GM-20 | 2026-11-14 |

## Datasets

### DS-GM-36. Contacts to tell

Covers: GM-19, GM-20; also the base of DS-GM-24's GM-30 states
Starts from: `gmail-notify-ready`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney |
| Mail | DS-GM-27 `tiny` (DS-GM-23's mailbox), with its contacts file replaced by C1 to C12 |
| Profiles | `tiny`: C1 to C12; `small`: DS-GM-27 `small`'s 60 contacts plus C1 to C12, which also gives the 12 of the twelve-picked state; `typical`: its 400 plus C1 to C12 |
| Sending | DS-GM-39 `ok` unless a state names a script; `proton` for the by-hand path |
| Markers | `DLPH-D36-`; a contact canary in each card (R-GM-144) |
| Checked in | [pick](#input-classes), [send](#input-classes), and formats `vcard` |

| # | Name | Emails | vCard | Proves |
| --- | --- | --- | --- | --- |
| C1 | Ada Brennan | `ada.brennan@example.com` | 3.0 | The plain case |
| C2 | Zoë Ñúñez-Gómez | `zoe@example.org`, then `zoe.nunez@example.org` with `TYPE=pref` | 3.0 | The preferred email, not the first |
| C3 | Анна Петрова | `anna.p@example.net`, then `anna@example.net` with `PREF=1` | 4.0 | The preferred email in 4.0 |
| C4 | 山田 花子 | `hanako@example.com`, `h.yamada@example.org`, no pref | 3.0 | The first |
| C5 | ليلى حداد | `leila@bücher.test` | 4.0 | IDN domain |
| C6 | Moonbeam | None; phone 555-0142 | 3.0 | No email: listed, not selectable |
| C7 | Maximiliana Theodora von Achternbusch-Pfeilschifter | `max.vab@northwind-logistics.test` | 3.0 | Long name, work domain |
| C8 | Ada Brennan (work) | `ADA.BRENNAN@example.com` | 3.0 | Case-only twin of C1: listed once |
| C9 | Kim Lowe | `kim lowe at example.net` | 3.0 | Malformed email |
| C10 | Jürgen Falk | `jürgen@example.net` | 4.0 | Non-ASCII local part (RFC 6531) |
| C11 | Mara Lindqvist | Her old and new addresses | 3.0 | Her own card: left out |
| C12 | Ola Brandt | `ola.brandt@acme-widgets.test`, folded, with a quoted-printable name | 3.0 | An odd but valid card |

The template comes from the app, and the data plants nothing in it. In `gmail-notify-picked`, the subject is edited to `New address · 新しいアドレス`. The body gains a line holding only `.`, a line starting `From `, and both addresses.

## Input classes

*Cases.* GM-19 is high risk (privacy, outside input). Its input classes are the `vcard` classes in [formats.md](formats.md). GM-20 is high risk (irreversible). Checks, input classes, and edge cases are side by side.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `notify-message` | Blank | Subject cleared; body cleared; both cleared; only spaces, tabs, U+00A0, U+3000, or line breaks | Refused, with the reason; no connection logged. A field of only blank characters is blank too | GM-20 | R-GM-140 |
| `notify-message` | Line breaks in the subject | CR LF then `Bcc: x@example.net`; a lone CR; a lone LF | One Subject header; no extra envelope recipient | GM-20 | R-GM-143 |
| `notify-message` | Lines SMTP or mbox treat specially | A body line that is `.` alone; one starting `..`; one starting `From ` | Each arrives whole after dot-stuffing | GM-20 | R-GM-143 |
| `notify-message` | Every script | Subject and body in each persona script; an emoji; Arabic with U+202E; combining marks | Decoded text equals what was typed | GM-20 | R-GM-143 |
| `notify-message` | Long | A 1 MB body with one 5,000-character line; a 2,000-character subject | Arrives intact; no line on the wire over 998 octets | GM-20 | R-GM-143 |
| `send-clock` | Local day edge | Sent at 2026-11-13T12:59:59Z and at 13:00:00Z, which are 23:59:59 and 00:00 on 14 November in Sydney | The Date header is valid RFC 5322 and names that instant | GM-20 | none |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `tell-cancel` | Cancel at the confirmation | No connection logged; the edits stay | GM-20 | R-GM-140 | typed at `gmail-notify-picked`, confirm |
| `tell-double-confirm` | Confirm pressed twice fast, and Enter held | Each recipient is sent once | GM-20 | none | typed at `gmail-notify-picked`, confirm |
| `tell-many` | About 400 recipients under `smtp-cap` | Each recipient logged once; no 452 left as a failure | GM-20 | none | stored in `gmail-notify-typical`, send |
| `tell-quit-mid` | Hard quit after 2 are accepted, then restart | Those 2 are never sent again; the rest are offered | GM-20 | none | stored in `gmail-notify-picked`, send and quit |
| `tell-by-hand-edit` | Told marks changed, then the app restarted | The marks stay; nothing is sent | GM-20 | R-GM-140 | typed at `gmail-notify-by-hand`, mark |

## Journey states

Each starts from an empty app home with DS-GM-36 `tiny`, Mara, AI off, no model, DS-GM-39 `ok`, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-notify-ready` | DS-GM-36 read and scanned.<br>• Prepare done with DS-GM-39 and Mara's new address; contacts marked copied<br>• Tell your contacts is open, nothing selected, the template shown. DS-GM-24's `gmail-ask-notify` starts here |
| `gmail-notify-copy-skipped` | As ready, with the contacts copy skipped |
| `gmail-notify-told-none` | From ready: none selected and the phase finished; nothing sent |
| `gmail-notify-picked` | From ready: C1, C2, C3, C4, and C7 selected; subject and body edited (DS-GM-36); not confirmed |
| `gmail-notify-some-failed` | From picked, sent under DS-GM-39 `smtp-mixed`: C1, C3, and C7 sent; C2 failed (550), C4 failed (451) |
| `gmail-notify-all-sent` | From picked, sent under `ok`: all five sent |
| `gmail-notify-by-hand` | As picked with DS-GM-39 `proton`: the addresses and message shown to copy; C1 and C2 recorded as told |
| `gmail-notify-imap` | Tomás on DS-GM-28 `small`, which has no contacts; Prepare done at `tomas@okafor.example.org` ; the step says contacts come with a Takeout archive |
| `gmail-notify-typical` | DS-GM-36 `typical`: every contact with an email selected; not confirmed |
| `gmail-notify-twelve-picked` | DS-GM-36 `small`: C1, C2, C3, C4, C7, C12, and the first 6 `small` contacts with a plain ASCII email selected. Subject and body edited as in picked. Not confirmed |
| `gmail-notify-twelve-ai` | As twelve-picked, with AI on and DS-GM-24's model stub as in `gmail-ask-notify`. No draft asked for |
| `gmail-notify-twelve-two-failed` | From twelve-picked, sent under `smtp-mixed`: 10 sent. C2 failed (550) and C4 failed (451). DS-GM-39's sign-in still stored. Retry offered for those 2 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
