# Notify contacts: data

### DS-GM-36. Contacts to tell

Covers: GM-19, GM-20; also the base of DS-GM-24's GM-30 states
Starts from: `gmail-notify-ready`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-GM-67) |
| Mail | DS-GM-27 `tiny` (DS-GM-23's mailbox), with its contacts file replaced by C1 to C12 |
| Profiles | `tiny`: C1 to C12; `small`: DS-GM-27 `small`'s 60 contacts plus C1 to C12, which also gives the 12 of the twelve-picked state; `typical`: its 400 plus C1 to C12 |
| Sending | DS-GM-39 `ok` unless a state names a script; `proton` for the by-hand path |
| Markers | `DLPH-D36-`; a contact canary in each card (R-GM-144) |
| Checked in | [pick.md](pick.md), [send.md](send.md), and formats `vcard` |

| # | Name | Emails | vCard | Proves |
| --- | --- | --- | --- | --- |
| C1 | Ada Brennan | `ada.brennan@example.com` | 3.0 | The plain case |
| C2 | Zoë Ñúñez-Gómez | `zoe@example.org`, then `zoe.nunez@example.org` with `TYPE=pref` | 3.0 | The preferred email, not the first |
| C3 | Анна Петрова | `anna.p@example.net`, then `anna@example.net` with `PREF=1` | 4.0 | The preferred email in 4.0 |
| C4 | 山田 花子 | `hanako@example.com`, `h.yamada@example.org`, no pref | 3.0 | The first |
| C5 | ليلى حداد | `leila@bücher.test` | 4.0 | IDN domain (R-GM-56) |
| C6 | Moonbeam | None; phone 555-0142 | 3.0 | No email: listed, not selectable |
| C7 | Maximiliana Theodora von Achternbusch-Pfeilschifter | `max.vab@northwind-logistics.test` | 3.0 | Long name, work domain |
| C8 | Ada Brennan (work) | `ADA.BRENNAN@example.com` | 3.0 | Case-only twin of C1: listed once |
| C9 | Kim Lowe | `kim lowe at example.net` | 3.0 | Malformed email |
| C10 | Jürgen Falk | `jürgen@example.net` | 4.0 | Non-ASCII local part (RFC 6531) |
| C11 | Mara Lindqvist | Her old and new addresses | 3.0 | Her own card: left out |
| C12 | Ola Brandt | `ola.brandt@acme-widgets.test`, folded, with a quoted-printable name | 3.0 | An odd but valid card |

The template comes from the app, and the data plants nothing in it. In `gmail-notify-picked`, the subject is edited to `New address · 新しいアドレス`. The body gains a line holding only `.`, a line starting `From `, and both addresses.
