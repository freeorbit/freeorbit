# Uplink test data: forwarding and filters

Flows: Forwarding and filters
Covers: GM-11, GM-12

Forwarding to the new address as the user's own mark, and the filters and labels list with its two marks, all with AI off and no model. The mail is DS-GM-23's mailbox through DS-GM-27, plus DS-GM-35's filter export.

The shared rules are in [core.md](core.md), [formats.md](formats.md), and [shared/rules.md](shared/rules.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-GM-134 | Input shape | DS-GM-35's filter export follows Gmail's Export on Filters (Google's "Create rules to filter your emails")<br>• it uses every criterion and action Ken's shape check finds<br>• and never guesses a property name (R-GM-47, R-GM-63) | GM-12 | 2026-11-13 |
| R-GM-135 | Never sent or stored | Filter criteria, a filter's forward-to address, and label names carry `DLPH-D35-CANARY-FILTER-<n>`; none reaches a request, a log, or an export | GM-12 | 2026-11-13 |
| R-GM-136 | State | The forwarding mark, the keep-a-copy choice, and each filter and label mark are checked again after a restart in the same app home | GM-11, GM-12 | 2026-11-13 |
| R-GM-137 | Stand-ins | Google's forwarding confirmation is planted in DS-GM-39's INBOX, from `forwarding-noreply@google.com`, with a fake code `DLPH-D35-CODE-<n>` and a link to `.invalid` | GM-11 | 2026-11-13 |

## Datasets

### DS-GM-35. Filters and labels archive

Covers: GM-11, GM-12
Starts from: `gmail-forward-ready`



The archive has no forwarding setting, because a Takeout does not show Gmail's settings. Whether forwarding is on is only ever the user's mark.

| # | Criteria | Action | Proves |
| --- | --- | --- | --- |
| L1 | From `alerts@northbank.test` | Label `Money/Bank`, skip the Inbox | Nested label |
| L2 | Subject has `DLPH-D35-CANARY-FILTER-1` | Star | Canary stays local (R-GM-135) |
| L3 | From `*@weekly-digest.test` | Delete | A destructive action is listed |
| L4 | To `mara.lindqvist+shop@gmail.test` | Label `Shopping` | Plus address |
| L5 | Has the words `Rechnung OR 領収書` | Label `Receipts ✓` | Non-ASCII criteria and label |
| L6 | From `club-news.test` | Forward to `mara.backup@example.org` | A filter that forwards, said in its row |
| L7 | Has an attachment, larger than 10 MB | Label `Big`, which no mail carries | A label only a filter names: no label row |
| L8 | From Ada Brennan | Never spam, mark important | A person as criterion |

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-GM-67) |
| Mail | DS-GM-27 `tiny` (DS-GM-23's mailbox) and its 4 user labels, with the filter export replaced by L1 to L8 |
| Profiles | `tiny`; `small`: DS-GM-27 `small`'s 12 labels and 5 filters plus L1 to L8; `typical`: DS-GM-27 `typical`'s 30 labels and 15 filters plus L1 to L8 |
| Variants | `nofilters`: no filter export in the archive; `imap`: Tomás on DS-GM-28 `small`, labels as folders, no filter export |
| New side | DS-GM-39 `ok`, or `inbox-confirm` once the address is added |
| Markers | `DLPH-D35-`; DS-GM-23 mail keeps `DLPH-D23-` (R-GM-131) |
| Checked in | [forward and filters](#checks) |

## Journey states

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

## Checks

*Filters and labels.* GM-12 has no Risk line, so it gets checks only.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-89 | `gmail-filters-listed` shows L1 to L8 and every DS-GM-23 `tiny` user label | GM-12 | R-GM-134 | |
| C-GM-90 | Each filter row shows its criteria and its action, L3's delete and L6's forward included | GM-12 | | |
| C-GM-91 | `Money/Bank` and `Receipts ✓` show whole, in their own script | GM-12 | R-GM-47 | |
| C-GM-92 | Nothing is recreated: neither the Gmail-side stand-in nor DS-GM-39 logs a command | GM-12 | R-GM-33, R-GM-133 | |
| C-GM-93 | Recreate myself and ignore are saved; `gmail-filters-marked` is the same after a restart | GM-12 | R-GM-136 | |
| C-GM-94 | `gmail-filters-none` lists the labels and says no filter export was found | GM-12 | R-GM-63 | |
| C-GM-95 | `small` and `typical` list each filter and label in the manifest once | GM-12 | R-GM-38 | |
| C-GM-96 | L2's canary is in no log, outgoing request, or export | GM-12 | R-GM-135, R-GM-23 | |
| C-GM-97 | Help says nothing is recreated for the user, and what each mark means | GM-12 | | walk |

*Forward new mail.* GM-11 has no Risk line, so it gets checks only.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-98 | In `gmail-forward-ready`, the steps say to add `mara.lindqvist@newmail.example.net` in Gmail, and that Google then sends a confirmation there | GM-11 | | |
| C-GM-99 | The step says whether forwarding is on is the user's own mark, since a Takeout cannot show Gmail's settings | GM-11 | | |
| C-GM-100 | Keep a copy in Gmail is chosen by default, and `gmail-forward-on-nocopy` keeps the other choice | GM-11 | | |
| C-GM-101 | In `gmail-forward-pending`, DS-GM-39's INBOX holds the confirmation; the app sends nothing and opens no link | GM-11 | R-GM-137, R-GM-32 | |
| C-GM-102 | Turning off from `gmail-forward-on` gives `gmail-forward-off` | GM-11 | | |
| C-GM-103 | The mark and the copy choice are the same after a restart | GM-11 | R-GM-136 | |
| C-GM-104 | The Gmail-side stand-in logs no command in any `gmail-forward-` state, the IMAP door included | GM-11 | R-GM-33, R-GM-100 | |
| C-GM-105 | `gmail-forward-proton` names the new address and reads nothing at the provider | GM-11 | R-GM-130 | |
| C-GM-106 | `gmail-forward-imap` uses Tomás's own-domain address | GM-11, GM-24 | | |
| C-GM-107 | Help says the user turns forwarding on in Gmail, and what Google sends to the new address | GM-11 | | walk |

## Gaps

No open gaps: the 2026-11-13 draft's questions are answered in the stories (38e).
