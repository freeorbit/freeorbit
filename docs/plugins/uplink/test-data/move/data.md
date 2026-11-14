# Move: data

### DS-GM-32. Move to Fastmail

Covers: GM-07, GM-08, GM-09, GM-10
Starts from: `gmail-setup-address-set`, `gmail-setup-ines-set`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-GM-37, R-GM-67) |
| Source | DS-GM-27 `small` (default); `typical` for 4 calendars<br>• `large` in 3 parts for progress, pause, and `drop`; `empty`; `ines`<br>• `oversize`: `small` plus Inbox messages at 64 MiB and one byte more<br>• Made at run time (R-GM-154) |
| Provider | Fastmail (R-GM-109), played by the provider stand-in, empty at the start (R-GM-31, R-GM-116) |
| Faults | `drop` at 40% of the manifest's largest nested user label; `refuse` on that label<br>• `lose` on one Inbox message; `refuse-one` on one Inbox message (R-GM-152)<br>• `hold` on Archived's APPEND at 62% of the selected copies (R-GM-159) |
| Files | The contacts `.vcf` and calendar `.ics` go under the scratch home (R-GM-61, R-GM-120); `ro` makes that folder read-only |
| Markers | `DLPH-D32-` in the fault label's name and the scratch path (R-GM-107) |
| Checked in | [mail.md](mail.md), [contacts.md](contacts.md), [calendar.md](contacts.md), [check.md](mail.md) |

For each profile, the manifest gives the folder list (R-GM-117), the messages per folder and selected in all, the contacts, and the events per calendar. A passing run shows the stand-in keeps each selected message once (R-GM-121), and the archive is unchanged (R-GM-119).

### DS-GM-33. Mail saved as a file, for Proton

Covers: GM-07, GM-08, GM-10
Starts from: `gmail-setup-file-address-set`

| Item | Value |
| --- | --- |
| Source | DS-GM-27 `small`; `ines` |
| Provider | Proton (R-GM-109); no provider stand-in (R-GM-122) |
| Output | One mbox (R-GM-60) under the scratch home, for [Proton's Import-Export app](https://proton.me/support/import-emails-import-export-app)<br>• The contacts `.vcf` beside it (R-GM-120) |
| Typed counts | N, N − 3, N + 3, and N − 88, where N is the manifest's selected count; 60 for contacts |
| Markers | `DLPH-D33-` in the scratch path |
| Faults | `ro` makes the save folder read-only; `full` fills it partway through the save (R-GM-188) |

DS-GM-34, the move from IMAP, is in [imap.md](data.md).

## Datasets

### DS-GM-34. Move from IMAP

Covers: GM-07, GM-08, GM-09, GM-10; GM-26's Move lines
Starts from: `gmail-setup-own-domain-set`

| Item | Value |
| --- | --- |
| Persona | Tomás, AI off, no model, fixed today 2026-11-13 in Europe/Berlin |
| Source | DS-GM-28 `small` over the Gmail IMAP stand-in (R-GM-97); `large` for progress |
| Provider | Fastmail stand-in, for `tomas@okafor.example.org` |
| Markers | `DLPH-D34-` in the scratch path; no contacts or calendars, since IMAP has none |
