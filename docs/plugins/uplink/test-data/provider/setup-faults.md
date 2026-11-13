# Set up: new address edge cases

GM-06 is high risk (outside input). D31; every row also checks that no stand-in logs a request (R-115).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `newaddr-edge-blanks` | Mara's address pasted with 2 leading spaces, a trailing tab, and a trailing newline | Accepted, stored without the blanks | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-unicode-blanks` | Edge U+00A0 and U+3000 around Mara's address | Trimmed like any blank, and stored without them | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-inner-space` | `mara lindqvist@newmail.example.net`, `mara.lindqvist@newmail .example.net`, `"mara lindqvist"@newmail.example.net` | Each refused | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-idn-ulabel` | `mara.lindqvist@bücher.example.net` | Refused | GM-06 | R-56, R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-idn-alabel` | `mara.lindqvist@xn--bcher-kva.example.net` | Accepted | GM-06 | R-56, R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-local-length` | Local part of 64 octets, then 65, at `newmail.example.net` | 64 accepted; 65 refused | GM-06 | R-158 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-total-length` | Whole address of 254 octets, then 255, from 63-octet labels under `example.net` | 254 accepted; 255 refused | GM-06 | R-158 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-old-address` | `mara.lindqvist@gmail.test`, and `mara.lindqvist@GMAIL.test` | Both refused as the old address | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-gmail` | `mara.new@gmail.com`, `mara.new@Gmail.COM` | Both refused; `googlemail.com` too | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-ip-domain` | `mara@192.0.2.10`, `mara@[192.0.2.10]`, `mara@[IPv6:2001:db8::1]` | Each refused | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-local-domain` | `mara@localhost`, `mara@box.local`, `mara@box.localhost`, `mara@new.invalid` | Each refused | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-malformed` | `mara@@newmail.example.net`, `@newmail.example.net`, and two addresses joined by a comma | Each refused | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-utf8-local` | `märta@newmail.example.net`, and a local part with U+200B | Refused: the address must be ASCII | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, enter address |
| `newaddr-huge-paste` | 1 MB of text pasted | Refused without the screen freezing; nothing stored | GM-06 | R-158 | typed at `gmail-provider-writable-picked`, paste |
| `newaddr-quit-unsaved` | Address typed, not accepted, then a hard quit and restart | Resumes on Set up; no address accepted; Move still waits | GM-06 | R-115 | typed at `gmail-provider-writable-picked`, type and quit |
| `newaddr-replace` | A second address accepted after the first | Only the second is stored, and Move shows it | GM-06 | R-115 | stored in `gmail-setup-address-set`, enter again |
