# Uplink test data: Choose a provider and Set up

Flows: Choose a provider; Set up the new account
Covers: GM-03, GM-04, GM-06

The provider list, the pick, and the guided signup, all with AI off and no model. Mara's mail is DS-GM-27 `small` (DS-GM-23's mailbox), and Tomás joins from `gmail-imap-at-setup` (DS-GM-28). Own domain (GM-24) is checked in [Assess's cases](assess/cases.md), and GM-05 in [the assistant](assistant.md).

## Rules

The shared rules are in [core.md](core.md) and [formats.md](formats.md).

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-115 | Stand-ins | craft | Typing, checking, and accepting the new address makes no request: every stand-in log stays empty across it | GM-06, GM-24 | 2026-11-13 |

## Datasets

### DS-GM-30. Providers and new addresses

Covers: GM-03, GM-04, GM-06, GM-24
Starts from: `gmail-assess-summary`, `gmail-provider-writable-picked`, `gmail-imap-at-setup`, `gmail-assess-ines`

**Provider lists.**

| Item | Value |
| --- | --- |
| Seed | `20261028`; the fixture lists are written by hand |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney |
| In the app | The shipped provider list, read only; states need Fastmail and Proton |
| Unit runs | Fixture list v1 (P1 to P4), v2 with P5 added, v3 as v2 without P4, and five one-gap lists, v1 with one fact blank in each |
| Markers | `DLPH-D30-` in each fixture provider's privacy text (R-GM-107) |
| Checked in | [list](#input-classes), [setup](#input-classes) |

| # | Fixture provider | Price | Domain | Encryption | Write flag |
| --- | --- | --- | --- | --- | --- |
| P1 | Lanternmail, `lanternmail.test` | Free tier | Paid only | At rest | yes |
| P2 | Quillbox, `quillbox.test` | No free tier | Included | End-to-end | no |
| P3 | Ñandú Mail, `nandu-mail.test` | Free tier | Paid only | Paid only; 400-character privacy text | yes |
| P4 | Harbor Post, `harbor-post.test` | Free tier | Not offered | At rest | no |
| P5 | Sparrowpost, `sparrowpost.test` (v2 only) | Free tier | Included | End-to-end | yes |

**New addresses.**

| Typed | Expect |
| --- | --- |
| `mara.lindqvist@newmail.example.net` | Accepted |
| `tomas@okafor.example.org`, by Tomás | Accepted, though it is not on the provider's domain (GM-24) |
| `ines.varga@newmail.example.net`, by Ines | Accepted |

Its refused and trimmed values are the `new-address` classes in [setup-faults](#input-classes).

## Input classes

*Cases.*

GM-06 is high risk (outside input). Classes are typed at `gmail-provider-writable-picked`, enter address. Every row also shows that no stand-in logs a request (R-GM-115).

GM-03 and GM-04, low risk. DS-GM-30, from `gmail-provider-list-open` unless a row says otherwise.

GM-06, high risk (outside input), input classes and edge cases in [setup-faults](#input-classes); GM-24 is in [Assess's cases](assess/cases.md). DS-GM-30, from `gmail-provider-writable-picked` unless a row says otherwise.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `new-address` | Well-formed | DS-GM-30's three addresses, one off the provider's domain | Accepted | GM-06, GM-24 | R-GM-19 |
| `new-address` | Blanks at the edges | Two leading spaces; a trailing tab; a trailing newline; U+00A0 and U+3000 around it | Trimmed, then accepted; stored without them | GM-06 | R-GM-115 |
| `new-address` | Empty or malformed | Empty; blanks only; `mara.lindqvist`; `mara.lindqvist@`; `@newmail.example.net`; `mara@@newmail.example.net`; two addresses joined by a comma | Refused | GM-06 | R-GM-115 |
| `new-address` | Inner space | `mara lindqvist@newmail.example.net`; `mara.lindqvist@newmail .example.net`; `"mara lindqvist"@newmail.example.net` | Refused | GM-06 | R-GM-115 |
| `new-address` | Not ASCII | `mara.lindqvist@bücher.example.net`; `märta@newmail.example.net`; a local part holding U+200B | Refused: the address must be ASCII | GM-06 | R-GM-115 |
| `new-address` | The old address | `mara.lindqvist@gmail.test`; `mara.lindqvist@GMAIL.test` | Refused as the old address | GM-06 | R-GM-115 |
| `new-address` | Gmail's own domains | `mara.new@gmail.com`; `mara.new@Gmail.COM`; `mara.new@googlemail.com` | Refused | GM-06 | R-GM-115 |
| `new-address` | A domain no mail reaches | `mara@192.0.2.10`; `mara@[192.0.2.10]`; `mara@[IPv6:2001:db8::1]`; `mara@localhost`; `mara@box.local`; `mara@box.localhost`; `mara@new.invalid` | Refused | GM-06 | R-GM-115 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `newaddr-quit-unsaved` | Address typed, not accepted, then a hard quit and restart | Resumes on Set up; no address accepted; Move still waits | GM-06 | R-GM-115 | typed at `gmail-provider-writable-picked`, type and quit |
| `newaddr-replace` | A second address accepted after the first, the second with edge blanks | Only the second is stored, trimmed, and Move shows it | GM-06 | R-GM-115 | stored in `gmail-setup-address-set`, enter again |

## Journey states

Each starts from an empty app home with DS-GM-27 `small`, Mara, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise. The shipped list must have Fastmail and Proton.

| State | What is already done |
| --- | --- |
| `gmail-provider-list-open` | From `gmail-assess-summary`, continued; the list is shown and nothing is picked |
| `gmail-provider-writable-picked` | From list-open: Fastmail picked; Set up shown, no address |
| `gmail-provider-pick-dropped` | From writable-picked, stored as data: the pick names Lanternmail, `lanternmail.test`, which the shipped list lacks |
| `gmail-provider-file-picked` | From list-open: Proton picked; Set up shown, no address |
| `gmail-provider-repicked` | From `gmail-move-mail-copied`: Proton picked in place of Fastmail |
| `gmail-setup-signup-paused` | From writable-picked: the guide shown, then paused and the app restarted |
| `gmail-setup-address-set` | From writable-picked: `mara.lindqvist@newmail.example.net` accepted; Move not started |
| `gmail-setup-file-address-set` | From file-picked: the same address accepted; Move not started |
| `gmail-setup-own-domain-set` | Tomás, from `gmail-imap-at-setup` with Fastmail: `tomas@okafor.example.org` accepted |
| `gmail-setup-ines-set` | Ines, from `gmail-assess-ines`: Fastmail picked, `ines.varga@newmail.example.net` accepted |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
