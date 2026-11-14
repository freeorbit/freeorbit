# Forwarding and filters: states

Each starts from an empty app home with DS-GM-35 `tiny`, Mara, AI off, no model, DS-GM-39 `ok`, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-forward-ready` | DS-GM-35 read and scanned. Prepare done with DS-GM-39 and Mara's new address, and Move marked done (R-GM-132). Forwarding is open with nothing marked |
| `gmail-forward-pending` | From ready: the user said the address is added in Gmail. DS-GM-39 `inbox-confirm` holds Google's confirmation. Not yet confirmed |
| `gmail-forward-on` | From pending: steps 1 (address added) and 2 (confirmed) done, forwarding marked on, keep a copy left at its default (on) |
| `gmail-forward-on-nocopy` | As on, with keep a copy turned off |
| `gmail-forward-off` | From on: turned off again on this step |
| `gmail-forward-proton` | As ready, with DS-GM-39 `proton` |
| `gmail-forward-imap` | Tomás: DS-GM-35 `imap` connected and scanned; Prepare done at `tomas@okafor.example.org` |
| `gmail-filters-listed` | From ready: Filters and labels open, no marks |
| `gmail-filters-marked` | As listed, but built from `gmail-forward-on` (copy kept): L1, L5, and `Money/Bank` marked recreate myself; L3 and L6 marked ignore; the rest unmarked |
| `gmail-filters-none` | DS-GM-35 `nofilters`: Filters and labels open, labels only |
