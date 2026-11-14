# Set up: cases

GM-06 is high risk (outside input). Classes are typed at `gmail-provider-writable-picked`, enter address. Every row also shows that no stand-in logs a request (R-GM-115).

GM-03 and GM-04, low risk. DS-GM-30, from `gmail-provider-list-open` unless a row says otherwise.

GM-06, high risk (outside input), input classes and edge cases in [setup-faults](#input-classes); GM-24 is in [Assess's cases](../assess/cases.md). DS-GM-31, from `gmail-provider-writable-picked` unless a row says otherwise.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `new-address` | Well-formed | DS-GM-31's three addresses, one off the provider's domain | Accepted | GM-06, GM-24 | R-GM-19 |
| `new-address` | Blanks at the edges | Two leading spaces; a trailing tab; a trailing newline; U+00A0 and U+3000 around it | Trimmed, then accepted; stored without them | GM-06 | R-GM-115 |
| `new-address` | Empty or malformed | Empty; blanks only; `mara.lindqvist`; `mara.lindqvist@`; `@newmail.example.net`; `mara@@newmail.example.net`; two addresses joined by a comma | Refused | GM-06 | R-GM-115 |
| `new-address` | Inner space | `mara lindqvist@newmail.example.net`; `mara.lindqvist@newmail .example.net`; `"mara lindqvist"@newmail.example.net` | Refused | GM-06 | R-GM-115 |
| `new-address` | Not ASCII | `mara.lindqvist@bücher.example.net`; `märta@newmail.example.net`; a local part holding U+200B | Refused: the address must be ASCII | GM-06 | R-GM-56, R-GM-115 |
| `new-address` | A-label domain | `mara.lindqvist@xn--bcher-kva.example.net` | Accepted | GM-06 | R-GM-56 |
| `new-address` | At and past RFC 5321 lengths | Local part of 64 octets, then 65, at `newmail.example.net`; whole address of 254 octets, then 255, from 63-octet labels under `example.net` | At the limit accepted; one past refused | GM-06 | R-GM-158 |
| `new-address` | Huge paste | 1 MB of text | Refused without the screen freezing; nothing stored | GM-06 | R-GM-158 |
| `new-address` | The old address | `mara.lindqvist@gmail.test`; `mara.lindqvist@GMAIL.test` | Refused as the old address | GM-06 | R-GM-115 |
| `new-address` | Gmail's own domains | `mara.new@gmail.com`; `mara.new@Gmail.COM`; `mara.new@googlemail.com` | Refused | GM-06 | R-GM-115 |
| `new-address` | A domain no mail reaches | `mara@192.0.2.10`; `mara@[192.0.2.10]`; `mara@[IPv6:2001:db8::1]`; `mara@localhost`; `mara@box.local`; `mara@box.localhost`; `mara@new.invalid` | Refused | GM-06 | R-GM-115 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `newaddr-quit-unsaved` | Address typed, not accepted, then a hard quit and restart | Resumes on Set up; no address accepted; Move still waits | GM-06 | R-GM-115 | typed at `gmail-provider-writable-picked`, type and quit |
| `newaddr-replace` | A second address accepted after the first, the second with edge blanks | Only the second is stored, trimmed, and Move shows it | GM-06 | R-GM-115 | stored in `gmail-setup-address-set`, enter again |
