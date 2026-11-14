# Assess: data

### DS-GM-27. Assess archives

Covers: GM-01, GM-02
Starts from: `gmail-prepare-started`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-GM-37, R-GM-67) |
| Mail | DS-GM-23's mailbox as a Takeout (R-GM-43, R-GM-44), with core.md's contacts and calendars for each profile |
| Profiles | `empty`, `tiny`, `small` (default), `typical`, `large` in 3 parts, `huge` opt-in; counts as core.md gives them |
| Variant | `ines`: Ines Varga, 7 messages from 2 services, an empty contacts file, no Calendar folder |
| Forms | ZIP by default; `small` also as `.tgz` |
| Markers | `DLPH-D27-`; path canary per R-GM-96 |
| Checked in | [read.md](read.md), [summary.md](read.md), [formats.md](../formats.md) |

The manifest gives each profile's counts and service estimate. A passing run shows the summary equals the manifest, and every part's bytes and modified time are unchanged (R-GM-94).

### DS-GM-28. IMAP door

Covers: GM-26; also GM-02 and GM-13 over IMAP
Starts from: `gmail-prepare-started`, as Tomás

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Tomás, AI off, no model, fixed today 2026-11-13 in Europe/Berlin |
| Mail | DS-GM-23's mailbox for the same profile, with Tomás as owner; services, counts, and dates as DS-GM-27 (R-GM-97) |
| Profiles | `tiny`; `small` (default); `large` for progress and drops |
| Server | The Gmail IMAP stand-in on loopback, which the app knows as `imap.gmail.com` (R-GM-31, R-GM-36, R-GM-52) |
| Folders | INBOX, All Mail (`\All`), Sent, Drafts, Spam (`\Junk`), Trash, Starred, Important, and DS-GM-23's labels (RFC 6154) |
| Password | One accepted fake, `DLPH-D28-CANARY-APPPW-1` (R-GM-30, R-GM-98) |
| Markers | `DLPH-D28-` |
| Checked in | [imap.md](imap.md), [summary.md](read.md), [domain.md](imap.md), [formats.md](../formats.md) |

No contacts and no calendars: IMAP does not carry them.
