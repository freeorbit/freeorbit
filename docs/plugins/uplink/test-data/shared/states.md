# Shared: journey states

Each starts from an empty app home with Mara, AI off, no model, and a fixed today of 2026-11-13 in Australia/Sydney, unless the row says otherwise. A state that needs Prepare or Move stores them as data (R-132).

| State | What is already done |
| --- | --- |
| `gmail-fresh` | Uplink installed and on. The journey is not started, nothing is loaded, and step help is shown |
| `gmail-prepare-started` | From fresh: the journey started and was left on Prepare's "Bring in your mail". No archive, no checklist, no copied mail |
| `gmail-assessed` | The same as `gmail-assess-summary`: D27 `small` read and the summary shown, not yet continued |
| `gmail-scan-complete` | The same as `gmail-discover-scanned`: D29 `tiny` scanned, 22 rows, the explanation shown, archive unchanged (R-94) |
| `gmail-overview-import-waiting` | D27 `small` read and scanned (40 rows), so Move and Accounts count one mailbox.<br>• Prepare done with D39 `proton` and Mara's new address.<br>• Move waits: mail saved as a file, not marked imported.<br>• Contacts saved and marked imported, no count typed.<br>• Calendar not started. The check waits on the mail import.<br>• Accounts: 6 handled (3 done, 1 skipped, 1 unsubscribe, 1 delete account instead).<br>• Finish not started. The overview suggests Move next |
| `gmail-overview-folder-failed` | D27 `small` read and scanned.<br>• Prepare done with Fastmail (R-109) and Mara's new address.<br>• Move: every folder copied but the fault label, failed under D32 `drop`.<br>• Contacts and calendar marked imported; no check yet.<br>• Forwarding as in `gmail-forward-pending`.<br>• Accounts: 3 handled (2 done, 1 unsubscribe).<br>• The Gmail stand-in logged no write. The overview suggests Move next |
| `gmail-overview-copying` | `gmail-move-copy-frozen` held at 62%, seen on the plugin overview.<br>• D27 `small` read, not scanned. Prepare done with Fastmail<br>• Accounts and Finish not started<br>• The overview suggests Move next<br>• It suggests Prepare until Prepare is done, then Move until Move's check is done<br>• It never suggests Accounts or Finish |
