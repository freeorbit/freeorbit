# Move: states

Each starts from an empty app home with D32 `small`, Mara, Fastmail, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-move-choosing` | From `gmail-setup-address-set`: the folder list, 60 contacts, and 2 calendars shown; nothing started |
| `gmail-move-copy-paused` | D32 `large`: mail paused at about half, two folders done and one partway; the app restarted |
| `gmail-move-label-dropped` | D32 with `drop`: the fault label failed; every other selected folder copied |
| `gmail-move-mail-copied` | From choosing: Spam, Trash, and one more user label excluded; the rest copied; contacts and calendars not started |
| `gmail-move-all-copied` | From mail-copied: contacts written, and one of the 2 calendars; the check not opened |
| `gmail-move-skipped-both` | From mail-copied: contacts and calendars skipped |
| `gmail-move-counts-off` | D32 with `lose`, all copied; the check open, with mail one short |
| `gmail-move-file-saved` | D33: mail saved as one file, not marked imported; contacts and calendars not started |
| `gmail-move-file-imported` | From file-saved: marked imported; no count typed yet |
| `gmail-move-imap-copied` | D34 `small`, Tomás: mail copied over IMAP; contacts and calendars not started |
| `gmail-move-empty` | D32 `empty`, from an accepted address; on Move |
| `gmail-move-ines` | D32 `ines`, from `gmail-setup-ines-set`; on Move |
