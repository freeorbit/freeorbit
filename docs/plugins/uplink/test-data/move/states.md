# Move: states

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
