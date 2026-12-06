# Assess: data

### DS-GM-27. Assess archives

Covers: GM-01, GM-02
Starts from: `gmail-prepare-started`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney |
| Mail | DS-GM-23's mailbox as a Takeout (R-GM-43, R-GM-44), with core.md's contacts and calendars for each profile<br>• From `small` up, some extras' mail in Spam, Trash, and Drafts<br>• Inbox mail flagged Starred, Important, or Unread at profiles.md's shares (D-GM-233) |
| Profiles | `empty`, `tiny`, `small` (default), `typical`, `large` in 3 parts, `huge` opt-in<br>• Counts as core.md gives them<br>• `large`'s 001: contacts and calendars, no mail<br>• Its 002 and 003 hold mail<br>• The manifest gives each part's kinds |
| Variant | `ines`: Ines Varga, 7 messages from 2 services, an empty contacts file, no Calendar folder |
| Forms | ZIP by default; `small` also as `.tgz` |
| Exports | Two more, same seed, in a second folder<br>• `later`: `small`'s mailbox a day later, mail only<br>• 12 newer messages marked `DLPH-D27-LATER-<n>`<br>• `contacts-only`: two hours after `later`<br>• 8 contacts and 1 calendar not in `small`, marked `DLPH-D27-CONTACTS-<n>` |
| Markers | `DLPH-D27-`; one path canary per export folder (R-GM-96): the earlier exports in path 1, `later` and `contacts-only` in path 2 |
| Checked in | [read](cases.md), [summary](cases.md), [formats.md](../formats.md) |

The manifest gives each profile's counts and service estimate. A passing run shows the summary equals the manifest, and every part's bytes and modified time are unchanged (R-GM-94). With several files, the summary equals the manifest for the files read, and mail comes from one export only.

### DS-GM-28. IMAP door

Covers: GM-26; also GM-02 and GM-13 over IMAP
Starts from: `gmail-prepare-started`, as Tomás

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Tomás, AI off, no model, fixed today 2026-11-13 in Europe/Berlin |
| Mail | DS-GM-23's mailbox for the same profile, with Tomás as owner; services, counts, and dates as DS-GM-27 |
| Profiles | `tiny`; `small` (default); `large` for progress and drops |
| Server | The Gmail IMAP stand-in on loopback, which the app knows as `imap.gmail.com` (R-GM-31, R-GM-36) |
| Folders | INBOX, All Mail (`\All`), Sent, Drafts, Spam (`\Junk`), Trash, Starred, Important, and DS-GM-23's labels (RFC 6154) |
| Password | One accepted fake, `DLPH-D28-CANARY-APPPW-1` (R-GM-30) |
| Takeout | DS-GM-27 `small` with Tomás as owner, for `gmail-imap-over-takeout` |
| Markers | `DLPH-D28-` |
| Checked in | [imap](cases.md), [summary](cases.md), [domain](cases.md), [formats.md](../formats.md) |

No contacts and no calendars: IMAP does not carry them.

## Journey states

Each starts from an empty app home, AI off, no model, fixed today 2026-11-13. The `gmail-assess-` states are Mara with DS-GM-27 `small`; the `gmail-imap-` states are Tomás with DS-GM-28 `small`, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-assess-picked` | DS-GM-27 `small` picked; name and size shown; nothing read |
| `gmail-assess-parts-missing` | DS-GM-27 `large` part 002 picked; 001 beside it offered and added; 003 absent; read; the summary names the parts read (D-GM-155) |
| `gmail-assess-files` | DS-GM-27 `large` 001 picked, then `contacts-only` added; 002 and 003 offered and not added; each file shows its name, size, and kinds; nothing read |
| `gmail-assess-files-gap` | DS-GM-27 `large` 001 and 003 picked; 002 named missing before the read, with read anyway offered |
| `gmail-assess-files-refused` | DS-GM-27 `small` picked, then `later` added and refused, with why; nothing read |
| `gmail-assess-files-replace` | From `gmail-assess-summary`: `later` added; the step asks to replace the mail |
| `gmail-assess-file-gone` | From `gmail-assess-summary`: the `small` archive moved out of its folder; on reopening, the step names it and offers to choose it again or forget the archive |
| `gmail-assess-empty` | DS-GM-27 `empty` read; the summary of zeros shown |
| `gmail-assess-ines` | DS-GM-27 `ines` read; the summary shown |
| `gmail-assess-forgotten` | From `gmail-assess-summary`: stopped, with forget asked; path and summary gone; archive unchanged |
| `gmail-imap-offered` | Prepare's "Bring in your mail" open, IMAP chosen, nothing typed |
| `gmail-imap-refused` | From offered: one wrong password tried; the refusal shown |
| `gmail-imap-connected` | Connected; folders and counts shown; password saved |
| `gmail-imap-scanned` | From connected: summary continued, scan finished; Move's contacts and calendar not started |
| `gmail-imap-disconnected` | From scanned: disconnected; scan rows kept |
| `gmail-imap-over-takeout` | Tomás's DS-GM-28 Takeout read, then DS-GM-28 `small` connected; mail counts from IMAP; the Takeout's files and summary forgotten at once (D-GM-166) |
 From scanned: one provider picked; on Set up, no address entered |
| `gmail-assess-summary` | DS-GM-27 `small` read and the summary shown; the user has not chosen to continue |
