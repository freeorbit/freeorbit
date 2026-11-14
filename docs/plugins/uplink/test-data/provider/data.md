# Choose a provider and Set up: data

### DS-GM-30. Provider lists

Covers: GM-03, GM-04
Starts from: `gmail-assess-summary`

| Item | Value |
| --- | --- |
| Seed | `20261028`; the fixture lists are written by hand |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-GM-37, R-GM-67) |
| In the app | The shipped provider list, read only; states need Fastmail and Proton (R-GM-109, R-GM-110) |
| Unit runs | Fixture list v1 (P1 to P4), v2 with P5 added (R-GM-110), v3 as v2 without P4 (R-GM-233), and five one-gap lists, v1 with one fact blank in each (R-GM-234) |
| Markers | `DLPH-D30-` in each fixture provider's privacy text (R-GM-107) |
| Checked in | [list.md](checks.md), [setup.md](checks.md) |

| # | Fixture provider | Price | Domain | Encryption | Write flag |
| --- | --- | --- | --- | --- | --- |
| P1 | Lanternmail, `lanternmail.test` | Free tier | Paid only | At rest | yes |
| P2 | Quillbox, `quillbox.test` | No free tier | Included | End-to-end | no |
| P3 | Ñandú Mail, `nandu-mail.test` | Free tier | Paid only | Paid only; 400-character privacy text | yes |
| P4 | Harbor Post, `harbor-post.test` | Free tier | Not offered | At rest | no |
| P5 | Sparrowpost, `sparrowpost.test` (v2 only) | Free tier | Included | End-to-end | yes |

### DS-GM-31. New addresses

Covers: GM-06, GM-24
Starts from: `gmail-provider-writable-picked`, `gmail-imap-at-setup`, `gmail-assess-ines`

| Typed | Expect |
| --- | --- |
| `mara.lindqvist@newmail.example.net` | Accepted |
| `tomas@okafor.example.org`, by Tomás | Accepted, though it is not on the provider's domain (GM-24) |
| `ines.varga@newmail.example.net`, by Ines | Accepted |

Its refused and trimmed values are the `new-address` classes in [setup-faults.md](checks.md).

## Journey states

Each starts from an empty app home with DS-GM-27 `small`, Mara, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise. The shipped list must have Fastmail and Proton (R-GM-109).

| State | What is already done |
| --- | --- |
| `gmail-provider-list-open` | From `gmail-assess-summary`, continued; the list is shown and nothing is picked |
| `gmail-provider-writable-picked` | From list-open: Fastmail picked; Set up shown, no address |
| `gmail-provider-pick-dropped` | From writable-picked, stored as data: the pick names Lanternmail, `lanternmail.test`, which the shipped list lacks (R-GM-233) |
| `gmail-provider-file-picked` | From list-open: Proton picked; Set up shown, no address |
| `gmail-provider-repicked` | From `gmail-move-mail-copied`: Proton picked in place of Fastmail |
| `gmail-setup-signup-paused` | From writable-picked: the guide shown, then paused and the app restarted |
| `gmail-setup-address-set` | From writable-picked: `mara.lindqvist@newmail.example.net` accepted; Move not started |
| `gmail-setup-file-address-set` | From file-picked: the same address accepted; Move not started |
| `gmail-setup-own-domain-set` | Tomás, from `gmail-imap-at-setup` with Fastmail: `tomas@okafor.example.org` accepted |
| `gmail-setup-ines-set` | Ines, from `gmail-assess-ines`: Fastmail picked, `ines.varga@newmail.example.net` accepted |
