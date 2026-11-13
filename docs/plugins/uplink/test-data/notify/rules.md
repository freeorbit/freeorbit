# Notify contacts: rules

The shared rules are in [core.md](../core.md), [formats.md](../formats.md), and [shared/rules.md](../shared/rules.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-138 | Input shape | D36's cards mix vCard 3.0 `TYPE=pref` and 4.0 `PREF=1`.<br>• Two emails with no pref, no email, a malformed email<br>• An IDN domain, a non-ASCII local part, a case-only twin<br>• The user's own card | GM-19, GM-20 | 2026-11-13 |
| R-139 | Never sent or stored | No delivered message's headers or body show another recipient's address or name | GM-20 | 2026-11-13 |
| R-140 | Never sent or stored | The send stand-in logs no connection before Confirm, and none after Cancel | GM-20 | 2026-11-13 |
| R-141 | Stand-ins | The SMTP stand-in plays scripted per-recipient replies with RFC 5321 §4.2 codes and RFC 3463 enhanced codes, and a 100-recipient limit (§4.5.3.1.8) | GM-20 | 2026-11-13 |
| R-142 | State | A recipient the stand-in accepted (250) is never sent to again, whether on Retry, after a dropped connection, or after a quit and restart | GM-20 | 2026-11-13 |
| R-143 | Input shape | Sent mail follows RFC 5322 with RFC 2047 subjects; a typed CR or LF never makes a new header, and a line longer than 998 octets arrives intact | GM-20 | 2026-11-13 |
| R-144 | Data markers | Each D36 card's note holds `DLPH-D36-CANARY-CONTACT-<n>`; it is in no sent message and no request | GM-19, GM-20, GM-30 | 2026-11-13 |
