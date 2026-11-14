# Notify contacts: cases

GM-19 is high risk (privacy, outside input). Its input classes are the `vcard` classes in [formats.md](../formats.md).

GM-20 is high risk (irreversible). Checks, input classes, and edge cases are side by side.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `notify-message` | Blank | Subject cleared; body cleared; both cleared; only spaces, tabs, U+00A0, U+3000, or line breaks | Refused, with the reason; no connection logged. A field of only blank characters is blank too | GM-20 | R-GM-140 |
| `notify-message` | Line breaks in the subject | CR LF then `Bcc: x@example.net`; a lone CR; a lone LF | One Subject header; no extra envelope recipient | GM-20 | R-GM-143 |
| `notify-message` | Lines SMTP or mbox treat specially | A body line that is `.` alone; one starting `..`; one starting `From ` | Each arrives whole after dot-stuffing | GM-20 | R-GM-143 |
| `notify-message` | Every script | Subject and body in each persona script; an emoji; Arabic with U+202E; combining marks | Decoded text equals what was typed | GM-20 | R-GM-143 |
| `notify-message` | Long | A 1 MB body with one 5,000-character line; a 2,000-character subject | Arrives intact; no line on the wire over 998 octets | GM-20 | R-GM-143 |
| `send-clock` | Local day edge | Sent at 2026-11-13T12:59:59Z and at 13:00:00Z, which are 23:59:59 and 00:00 on 14 November in Sydney | The Date header is valid RFC 5322 and names that instant | GM-20 | R-GM-37, R-GM-49 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `tell-cancel` | Cancel at the confirmation | No connection logged; the edits stay | GM-20 | R-GM-140 | typed at `gmail-notify-picked`, confirm |
| `tell-double-confirm` | Confirm pressed twice fast, and Enter held | Each recipient is sent once | GM-20 | R-GM-142 | typed at `gmail-notify-picked`, confirm |
| `tell-many` | About 400 recipients under `smtp-cap` | Each recipient logged once; no 452 left as a failure | GM-20 | R-GM-141, R-GM-142 | stored in `gmail-notify-typical`, send |
| `tell-quit-mid` | Hard quit after 2 are accepted, then restart | Those 2 are never sent again; the rest are offered | GM-20 | R-GM-142 | stored in `gmail-notify-picked`, send and quit |
| `tell-by-hand-edit` | Told marks changed, then the app restarted | The marks stay; nothing is sent | GM-20 | R-GM-130, R-GM-140 | typed at `gmail-notify-by-hand`, mark |
