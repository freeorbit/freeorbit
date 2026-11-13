# Downlink test data: shared journey states

The states that more than one flow area starts from. Each one is on today `2026-05-14`, `Europe/Berlin`, unless its row says otherwise. Each flow area's own states are in its `states.md`.

| State | What is already done |
| --- | --- |
| `downlink-fresh` | Nothing. Where I live is not set, there are no companies, and list v1 is loaded |
| `downlink-lives-gb` | `p-uk` set to GB. No companies |
| `downlink-lives-de-by` | `p-eu` set to DE, state `DE-BY`. No companies |
| `downlink-lives-no` | `p-eea` set to NO. No companies |
| `downlink-lives-ch` | `p-out` set to CH, which is not covered. No companies |
| `downlink-ch-hand-kept` | From `downlink-lives-ch`: Moss & Pike typed by hand, with one access request kept by hand and sent `2026-04-20`, with no due date |
| `downlink-four-not-sent` | From `downlink-lives-gb`: Bright Kettle, Larkspur Rail, and Hollin & Daughters picked from the list, and Moss & Pike typed by hand, each Not sent |
| `downlink-one-sent-gb` | From `downlink-four-not-sent`: an access request to Bright Kettle sent by email on `2026-04-20`, due `2026-05-20`, letter as sent carrying `DLCANARY-SH-1` |
| `downlink-small-mix` | The small profile for `p-uk`, spread as in [sizes.md](sizes.md) |
| `downlink-medium-mix` | The medium profile for `p-uk` |
| `downlink-large-mix` | The large profile for `p-uk` |
| `downlink-gb-in-flight` | From `downlink-four-not-sent`, with Quillon Bank picked too and Rhea's details kept for each:<br>• Bright Kettle: access by email, sent 2026-03-10, due 2026-04-10, nothing since, late<br>• Larkspur Rail: access by form, sent 2026-03-02, extended 2026-03-20 to 2026-06-02<br>• Hollin & Daughters: erasure by post, sent 2026-04-01, arrived 2026-04-06, due 2026-05-06<br>• … refused 2026-04-30 with a `SYNTHETIC:` reason<br>• Quillon Bank: access by email, sent 2026-03-30, due 2026-04-30, late<br>• … answered in part 2026-04-28, a copy and purposes ticked, `TEST-REF-QB-01`<br>• Moss & Pike: objection by email, sent 2026-04-20, acknowledged 2026-04-22, due 2026-05-20<br>• … answered in part recorded and undone on 2026-05-02<br>• one note per request carries `DLCANARY-SH-11` to `-15` |
| `downlink-gb-closed-set` | From `downlink-gb-in-flight`, plus:<br>• Netflix: erasure by email, sent 2025-10-01, answered in full 2025-10-20<br>• … closed done 2025-11-14, check 2026-05-14, due today<br>• Tamarind Outfitters: access and erasure, sent 2026-01-05, answered in full 2026-02-01<br>• … closed done 2026-02-03, check 2026-08-03<br>• Ostrava Lamps: objection, sent 2026-01-12, given up 2026-03-01 while sent<br>• close notes carry `DLCANARY-SH-16` to `-18` |
| `downlink-ch-hand-kept-empty` | From `downlink-lives-ch`: Moss & Pike typed by hand, with one access request kept by hand:<br>• not sent, no due date, and `p-out`'s details blank<br>• its letter is the plain letter (DR-07), empty until 38h builds it |
