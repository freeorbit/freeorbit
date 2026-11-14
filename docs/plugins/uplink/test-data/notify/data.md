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
| Checked in | [pick.md](checks.md), [send.md](checks.md), and formats `vcard` |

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

## Journey states

Each starts from an empty app home with DS-GM-36 `tiny`, Mara, AI off, no model, DS-GM-39 `ok`, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-notify-ready` | DS-GM-36 read and scanned.<br>• Prepare done with DS-GM-39 and Mara's new address; contacts marked copied (R-GM-132)<br>• Tell your contacts is open, nothing selected, the template shown. DS-GM-24's `gmail-ask-notify` starts here |
| `gmail-notify-copy-skipped` | As ready, with the contacts copy skipped |
| `gmail-notify-told-none` | From ready: none selected and the phase finished; nothing sent |
| `gmail-notify-picked` | From ready: C1, C2, C3, C4, and C7 selected; subject and body edited (DS-GM-36); not confirmed |
| `gmail-notify-some-failed` | From picked, sent under DS-GM-39 `smtp-mixed`: C1, C3, and C7 sent; C2 failed (550), C4 failed (451) |
| `gmail-notify-all-sent` | From picked, sent under `ok`: all five sent |
| `gmail-notify-by-hand` | As picked with DS-GM-39 `proton`: the addresses and message shown to copy; C1 and C2 recorded as told |
| `gmail-notify-imap` | Tomás on DS-GM-28 `small`, which has no contacts; Prepare done at `tomas@okafor.example.org` ; the step says contacts come with a Takeout archive |
| `gmail-notify-typical` | DS-GM-36 `typical`: every contact with an email selected; not confirmed |
| `gmail-notify-twelve-picked` | DS-GM-36 `small`: C1, C2, C3, C4, C7, C12, and the first 6 `small` contacts with a plain ASCII email selected. Subject and body edited as in picked. Not confirmed |
| `gmail-notify-twelve-ai` | As twelve-picked, with AI on and DS-GM-24's model stub as in `gmail-ask-notify`. No draft asked for |
| `gmail-notify-twelve-two-failed` | From twelve-picked, sent under `smtp-mixed`: 10 sent. C2 failed (550) and C4 failed (451). DS-GM-39's sign-in still stored (R-GM-132). Retry offered for those 2 |
