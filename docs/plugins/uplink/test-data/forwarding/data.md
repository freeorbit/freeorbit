# Forwarding and filters: data

### D35. Filters and labels archive

Covers: GM-11, GM-12
Starts from: `gmail-forward-ready`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-67) |
| Mail | D27 `tiny` (D23's mailbox) and its 4 user labels, with the filter export replaced by L1 to L8 |
| Profiles | `tiny`; `small`: D27 `small`'s 12 labels and 5 filters plus L1 to L8; `typical`: D27 `typical`'s 30 labels and 15 filters plus L1 to L8 |
| Variants | `nofilters`: no filter export in the archive; `imap`: Tomás on D28 `small`, labels as folders, no filter export |
| New side | D39 `ok`, or `inbox-confirm` once the address is added |
| Markers | `DLPH-D35-`; D23 mail keeps `DLPH-D23-` (R-131) |
| Checked in | [forward.md](forward.md), [filters.md](filters.md) |

| # | Criteria | Action | Proves |
| --- | --- | --- | --- |
| L1 | From `alerts@northbank.test` | Label `Money/Bank`, skip the Inbox | Nested label |
| L2 | Subject has `DLPH-D35-CANARY-FILTER-1` | Star | Canary stays local (R-135) |
| L3 | From `*@weekly-digest.test` | Delete | A destructive action is listed |
| L4 | To `mara.lindqvist+shop@gmail.test` | Label `Shopping` | Plus address |
| L5 | Has the words `Rechnung OR 領収書` | Label `Receipts ✓` | Non-ASCII criteria and label |
| L6 | From `club-news.test` | Forward to `mara.backup@example.org` | A filter that forwards, said in its row |
| L7 | Has an attachment, larger than 10 MB | Label `Big`, which no mail carries | A label only a filter names: no label row |
| L8 | From Ada Brennan | Never spam, mark important | A person as criterion |

The archive has no forwarding setting, because a Takeout does not show Gmail's settings. Whether forwarding is on is only ever the user's mark.
