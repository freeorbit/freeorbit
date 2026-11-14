# Notify contacts: states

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
