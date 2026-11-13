# Choose a provider and Set up: data

### D30. Provider lists

Covers: GM-03, GM-04
Starts from: `gmail-assess-summary`

| Item | Value |
| --- | --- |
| Seed | `20261028`; the fixture lists are written by hand |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-37, R-67) |
| In the app | The shipped provider list, read only; states need Fastmail and Proton (R-109, R-110) |
| Unit runs | Fixture list v1 (P1 to P4), and v2 with P5 added (R-110) |
| Markers | `DLPH-D30-` in each fixture provider's privacy text (R-107) |
| Checked in | [list.md](list.md), [setup.md](setup.md) |

| # | Fixture provider | Price | Domain | Encryption | Write flag |
| --- | --- | --- | --- | --- | --- |
| P1 | Lanternmail, `lanternmail.test` | Free tier | Paid only | At rest | yes |
| P2 | Quillbox, `quillbox.test` | No free tier | Included | End-to-end | no |
| P3 | Ñandú Mail, `nandu-mail.test` | Free tier | Paid only | Paid only; 400-character privacy text | yes |
| P4 | Harbor Post, `harbor-post.test` | Free tier | Not offered | At rest | no |
| P5 | Sparrowpost, `sparrowpost.test` (v2 only) | Free tier | Included | End-to-end | yes |

### D31. New addresses

Covers: GM-06, GM-24
Starts from: `gmail-provider-writable-picked`, `gmail-imap-at-setup`

| Typed | Expect |
| --- | --- |
| `mara.lindqvist@newmail.example.net` | Accepted |
| `tomas@okafor.example.org`, by Tomás | Accepted, though it is not on the provider's domain (GM-24) |
| `ines.varga@newmail.example.net`, by Ines | Accepted |
| Empty; `mara.lindqvist`; `mara.lindqvist@` | Not accepted |

The check trims edge blanks and refuses inner spaces, a Unicode IDN domain (punycode is fine), RFC 5321 lengths, the old address on any domain, gmail.com, IP domains, and `.invalid`, `.local`, `.localhost`.
