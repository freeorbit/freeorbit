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
| Checked in | [read.md](checks.md), [summary.md](checks.md), [formats.md](../formats.md) |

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
| Checked in | [imap.md](checks.md), [summary.md](checks.md), [domain.md](checks.md), [formats.md](../formats.md) |

No contacts and no calendars: IMAP does not carry them.

## Journey states

Each starts from an empty app home, AI off, no model, fixed today 2026-11-13. The `gmail-assess-` states are Mara with DS-GM-27 `small`; the `gmail-imap-` states are Tomás with DS-GM-28 `small`, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-assess-picked` | DS-GM-27 `small` picked; name and size shown; nothing read |
| `gmail-assess-parts-missing` | DS-GM-27 `large` part 002 picked; 001 beside it, 003 absent; the last part cannot be seen missing, so the summary names the parts read (D-GM-093) |
| `gmail-assess-empty` | DS-GM-27 `empty` read; the summary of zeros shown |
| `gmail-assess-ines` | DS-GM-27 `ines` read; the summary shown |
| `gmail-assess-forgotten` | From `gmail-assess-summary`: stopped, with forget asked; path and summary gone; archive unchanged |
| `gmail-imap-offered` | Prepare's "Bring in your mail" open, IMAP chosen, nothing typed |
| `gmail-imap-refused` | From offered: one wrong password tried; the refusal shown |
| `gmail-imap-connected` | Connected; folders and counts shown; password saved |
| `gmail-imap-scanned` | From connected: summary continued, scan finished; Move's contacts and calendar not started |
| `gmail-imap-disconnected` | From scanned: disconnected; scan rows kept |
| `gmail-imap-at-setup` | From scanned: one provider picked; on Set up, no address entered |
| `gmail-assess-summary` | DS-GM-27 `small` read and the summary shown; the user has not chosen to continue |
