# Assess: data

### D27. Assess archives

Covers: GM-01, GM-02
Starts from: `gmail-prepare-started`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-37, R-67) |
| Mail | D23's mailbox as a Takeout (R-43, R-44), with core.md's contacts and calendars for each profile |
| Profiles | `empty`, `tiny`, `small` (default), `typical`, `large` in 3 parts, `huge` opt-in; counts as core.md gives them |
| Variant | `ines`: Ines Varga, 7 messages from 2 services, an empty contacts file, no Calendar folder |
| Forms | ZIP by default; `small` also as `.tgz` |
| Markers | `DLPH-D27-`; path canary per R-96 |
| Checked in | [read.md](read.md), [summary.md](summary.md), [formats.md](../formats.md) |

The manifest gives each profile's counts and service estimate. A passing run shows the summary equals the manifest, and every part's bytes and modified time are unchanged (R-94).

### D28. IMAP door

Covers: GM-26; also GM-02 and GM-13 over IMAP
Starts from: `gmail-prepare-started`, as Tomás

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Tomás, AI off, no model, fixed today 2026-11-13 in Europe/Berlin |
| Mail | D23's mailbox for the same profile, with Tomás as owner; services, counts, and dates as D27 (R-97) |
| Profiles | `tiny`; `small` (default); `large` for progress and drops |
| Server | The Gmail IMAP stand-in on loopback, which the app knows as `imap.gmail.com` (R-31, R-36, R-52) |
| Folders | INBOX, All Mail (`\All`), Sent, Drafts, Spam (`\Junk`), Trash, Starred, Important, and D23's labels (RFC 6154) |
| Password | One accepted fake, `DLPH-D28-CANARY-APPPW-1` (R-30, R-98) |
| Markers | `DLPH-D28-` |
| Checked in | [imap.md](imap.md), [summary.md](summary.md), [domain.md](domain.md), [formats.md](../formats.md) |

No contacts and no calendars: IMAP does not carry them.
