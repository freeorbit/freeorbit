# Notify contacts: send faults

GM-20 is high risk (irreversible). Each row runs against D39 with the script it names.

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `tell-cancel` | Cancel at the confirmation | No connection logged; the edits stay | GM-20 | R-140 | typed at `gmail-notify-picked`, confirm |
| `tell-double-confirm` | Confirm pressed twice fast, and Enter held | Each recipient is sent once | GM-20 | R-142 | typed at `gmail-notify-picked`, confirm |
| `tell-blank-message` | Subject and body cleared | Refused with the reason; nothing sent | GM-20 | R-140 | typed at `gmail-notify-picked`, confirm |
| `tell-header-inject` | Subject typed with CR LF `Bcc: x@example.net` | One Subject header; no extra recipient in the envelope | GM-20 | R-143 | typed at `gmail-notify-picked`, send |
| `tell-dot-from` | Body lines `.` alone and `From ` at the start | Arrive whole after dot-stuffing | GM-20 | R-143 | typed at `gmail-notify-picked`, send |
| `tell-scripts` | Subject and body in every persona script, plus an emoji | Decoded text equals what was typed | GM-20 | R-143 | typed at `gmail-notify-picked`, send |
| `tell-huge-body` | A 1 MB body with one 5,000-character line | Arrives intact; no line over 998 octets on the wire | GM-20 | R-143 | typed at `gmail-notify-picked`, send |
| `tell-huge-list` | About 400 recipients under `smtp-cap` | Each recipient logged once; no 452 left as a failure | GM-20 | R-141, R-142 | stored in `gmail-notify-typical`, send |
| `tell-twin` | C1 and C8 both selected | That address is in the envelope at most once | GM-20 | R-142 | typed at `gmail-notify-ready`, send |
| `tell-malformed` | C9 selected, if the UI lets it be | Can be picked; fails at send as not a usable address; never in an envelope | GM-20 | R-143 | typed at `gmail-notify-ready`, send |
| `tell-idn` | C5 | Delivered to the A-label, or by SMTPUTF8 | GM-20 | R-56 | typed at `gmail-notify-ready`, send |
| `tell-utf8-local` | C10 under `smtp-mixed` | C10 fails with a reason; the rest are sent | GM-20 | R-141 | typed at `gmail-notify-ready`, send |
| `tell-drop-mid` | `smtp-drop` with the five of `gmail-notify-picked` | 2 stay sent; 3 offered for Retry | GM-20 | R-142 | stored in `gmail-notify-picked`, send |
| `tell-quit-mid` | Hard quit after 2 accepted, then restart | Those 2 never sent again; the rest offered | GM-20 | R-142 | stored in `gmail-notify-picked`, send and quit |
| `tell-auth-refused` | `smtp-auth-refused` | Nothing sent or recorded as told; says why | GM-20 | R-25 | stored in `gmail-notify-picked`, send |
| `tell-date-edge` | Sent at 2026-11-13T13:30Z, which is 00:30 on 14 November in Sydney | The Date header is valid RFC 5322 with offset +1100 | GM-20 | R-49 | date at `gmail-notify-picked`, send |
| `tell-by-hand-edit` | Told marks changed, then the app restarted | The marks stay; nothing is sent | GM-20 | R-140 | typed at `gmail-notify-by-hand`, mark |
