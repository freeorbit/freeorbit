# Uplink test data: notify contacts

Flows: Notify contacts
Covers: GM-19, GM-20

Choosing who to tell, editing the template, and sending from the new address, or copying the message out where the app cannot send, all with AI off and no model. DS-GM-36 is also the base of DS-GM-24's GM-30 states, through `gmail-notify-ready`.

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-GM-36, the contacts to tell; the `gmail-notify-` states |
| [cases.md](cases.md) | Choose who to tell (GM-19); edit and send (GM-20): input classes, edge cases |

## Rules

The shared rules are in [core.md](../core.md), [formats.md](../formats.md), and [shared/rules.md](../shared/rules.md).

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-138 | Input shape | craft | DS-GM-36's cards mix vCard 3.0 `TYPE=pref` and 4.0 `PREF=1`.<br>• Two emails with no pref, no email, a malformed email<br>• An IDN domain, a non-ASCII local part, a case-only twin<br>• The user's own card | GM-19, GM-20 | 2026-11-13 |
| R-GM-139 | Never sent or stored | safety | No delivered message's headers or body show another recipient's address or name | GM-20 | 2026-11-13 |
| R-GM-140 | Never sent or stored | safety | The send stand-in logs no connection before Confirm, and none after Cancel | GM-20 | 2026-11-13 |
| R-GM-141 | Stand-ins | craft | The SMTP stand-in plays scripted per-recipient replies with RFC 5321 §4.2 codes and RFC 3463 enhanced codes, and a 100-recipient limit (§4.5.3.1.8) | GM-20 | 2026-11-13 |
| R-GM-142 | State | product | A recipient the stand-in accepted (250) is never sent to again, whether on Retry, after a dropped connection, or after a quit and restart | GM-20 | 2026-11-13 |
| R-GM-143 | Input shape | safety | Sent mail follows RFC 5322 with RFC 2047 subjects; a typed CR or LF never makes a new header, and a line longer than 998 octets arrives intact | GM-20 | 2026-11-13 |
| R-GM-144 | Data markers | craft | Each DS-GM-36 card's note holds `DLPH-D36-CANARY-CONTACT-<n>`; it is in no sent message and no request | GM-19, GM-20, GM-30 | 2026-11-13 |
| R-GM-215 | Stand-ins | craft | Some SMTP stand-in refusal texts hold the sign-in canary, HTML, or a `javascript:` link.<br>• A run shows the app removes the canary<br>• It shows the rest as plain text | GM-20 | 2026-11-14 |
| R-GM-216 | Trust | safety | Contact names, card notes, and SMTP reply texts are outside text.<br>• They are shown as plain text<br>• Nothing in them runs or opens | GM-19, GM-20 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
