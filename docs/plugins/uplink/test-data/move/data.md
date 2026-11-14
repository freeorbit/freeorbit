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

## Journey states

Each starts from an empty app home with DS-GM-32 `small`, Mara, Fastmail, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-move-choosing` | From `gmail-setup-address-set`: the folder list, 60 contacts, and 2 calendars shown; nothing started |
| `gmail-move-copy-paused` | DS-GM-32 `large`: mail paused at about half, two folders done and one partway; the app restarted |
| `gmail-move-label-dropped` | DS-GM-32 with `drop`: the fault label failed; every other selected folder copied |
| `gmail-move-copy-frozen` | From choosing, DS-GM-32 `small` with `hold` (R-GM-159, R-GM-160).<br>• Spam and Trash left unticked (R-GM-117), shown excluded with Include<br>• Contacts written<br>• Inbox copied in a first run<br>• Every other selected folder copying in a second run<br>• Held on Archived's APPEND at 62% of the selected copies<br>• Then paused there<br>• No folder failed: a drop fails every folder in its run<br>• And a retry resets a failed folder<br>• The app pauses a running job at its start<br>• So the screen shows it paused |
| `gmail-move-mail-copied` | From choosing: Spam, Trash, and one more user label excluded; the rest copied; contacts and calendars not started |
| `gmail-move-all-copied` | From mail-copied: contacts written, and one of the 2 calendars; the check not opened |
| `gmail-move-skipped-both` | From mail-copied: contacts and calendars skipped |
| `gmail-move-counts-off` | DS-GM-32 with `lose`, all copied; the check open, with mail one short |
| `gmail-move-file-saved` | DS-GM-33: mail saved as one file, not marked imported; contacts and calendars not started |
| `gmail-move-file-contacts-saved` | From file-saved: 60 contacts saved as one `.vcf` under DS-GM-33's scratch home.<br>• Not marked imported<br>• The step shows the folder, 60, Save again, and "I imported them"<br>• Save again asks where to save, `contacts.vcf` by default<br>• It clears the saved and imported marks<br>• The same path replaces the `.vcf`<br>• Another path writes a second file beside it<br>• Move then names only the new one |
| `gmail-move-file-imported` | From file-saved: marked imported; no count typed yet |
| `gmail-move-file-counts-typed` | From file-imported: mail count typed as N − 88.<br>• Contacts saved, marked imported, count typed as 60. Calendars skipped<br>• The check open<br>• Mail's difference offers "Back to Mail" and "Accept and continue"<br>• It offers no Retry<br>• Back to Mail only opens the Mail step<br>• Save again there clears the import mark and the typed count<br>• So the count is asked again after the next import<br>• The count can also be typed again on the check |
| `gmail-move-imap-copied` | DS-GM-34 `small`, Tomás: mail copied over IMAP; contacts and calendars not started |
| `gmail-move-imap-ready` | DS-GM-34 `small`, Tomás, from `gmail-setup-own-domain-set`.<br>• Move open with DS-GM-28's folders and their counts as read, nothing copied<br>• Contacts open, saying they need a Takeout archive, with Skip |
| `gmail-move-empty` | DS-GM-32 `empty`, from an accepted address; on Move |
| `gmail-move-ines` | DS-GM-32 `ines`, from `gmail-setup-ines-set`; on Move |
