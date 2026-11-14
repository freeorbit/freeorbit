# Set up: checks

GM-06 is high risk (outside input). Classes are typed at `gmail-provider-writable-picked`, enter address. Every row also shows that no stand-in logs a request (R-GM-115).

## Checks

*The list and the pick.*

GM-03 and GM-04, low risk. DS-GM-30, from `gmail-provider-list-open` unless a row says otherwise.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-157 | Every provider in the shipped list shows, one row each | GM-03 | R-GM-110 | |
| C-GM-158 | Each row states privacy, price, own domain, encryption, and storage | GM-03 | | |
| C-GM-159 | Each price names the free tier, or that there is none, and when a domain or encryption needs a paid plan; there is no full price table | GM-03 | R-GM-111 | |
| C-GM-160 | The snapshot's date shows, with advice to check prices on the provider's site | GM-03 | R-GM-112 | |
| C-GM-161 | A provider's site link goes to the link stand-in, which logs it | GM-03 | R-GM-114 | |
| C-GM-162 | No score, rank, match, or "recommended" shows, and no row is hidden | GM-03 | | |
| C-GM-163 | The order is the list's, for Mara, for Tomás at `gmail-imap-at-setup`, and after a restart | GM-03 | R-GM-113 | |
| C-GM-164 | Unit: from v1 to v2, P5 is one more row with the same five facts | GM-03 | R-GM-110 | |
| C-GM-165 | Build: each of the five one-gap lists fails, naming the provider and the blank fact; no list with a gap reaches a screen | GM-03 | R-GM-234 | |
| C-GM-166 | The help says what each column means, and that nothing is scored or picked for me | GM-03 | | walk |
| C-GM-167 | Nothing is picked when the list opens | GM-04 | | |
| C-GM-168 | Picking Fastmail gives `gmail-provider-writable-picked`, and the pick survives a restart | GM-04 | R-GM-109 | |
| C-GM-169 | Unit: P3 picked on v1, then v2 arrives; P3 stays picked | GM-04 | R-GM-110 | |
| C-GM-170 | Unit: P4 picked on v1, then v3 arrives without P4; the pick reads as none | GM-04 | R-GM-233 | |
| C-GM-171 | In `gmail-provider-pick-dropped`, the pick reads as none and Set up asks me to pick again | GM-04 | R-GM-233 | |
| C-GM-172 | In `gmail-provider-repicked`, the Fastmail stand-in still holds every copied message, and its log shows no delete or EXPUNGE, and Move notes "Copied to Fastmail" | GM-04 | R-GM-116, R-GM-121 | |
| C-GM-173 | The same help says I can change the pick later and copied mail stays | GM-04 | | |

*# Set up the new account.*

GM-06, high risk (outside input), input classes and edge cases in [setup-faults.md](checks.md); GM-24 is in [assess/domain.md](../assess/checks.md). DS-GM-31, from `gmail-provider-writable-picked` unless a row says otherwise.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-174 | The guide names Fastmail here, and Proton in `gmail-provider-file-picked` | GM-06 | R-GM-109 | |
| C-GM-175 | The guide says the plugin cannot create the account, pay, or pass identity checks | GM-06 | | |
| C-GM-176 | The guide's signup link goes to the link stand-in | GM-06 | R-GM-114 | |
| C-GM-177 | Each refused `new-address` class leaves Move unable to start; a Well-formed one, off the provider's domain too, lets it start | GM-06, GM-24 | R-GM-19 | |
| C-GM-178 | No stand-in logs a request while the address is typed and checked | GM-06 | R-GM-115 | |
| C-GM-179 | `gmail-setup-signup-paused` resumes on Set up with Fastmail's guide | GM-06 | | |
| C-GM-180 | A pick changed before the address is entered changes the guide to the new provider | GM-04, GM-06 | | |
| C-GM-181 | The accepted address survives a restart, and Move shows it | GM-06 | | |
| C-GM-182 | The help says what I do on the provider's site, what the plugin cannot do, and when to come back | GM-06 | | walk |
| C-GM-183 | An accepted address is stored without its edge blanks (`new-address` Blanks at the edges), and Move and later phases show it so | GM-06 | R-GM-115, R-GM-158 | |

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
