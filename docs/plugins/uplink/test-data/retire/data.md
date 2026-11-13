# Watch and retire: data

### D37. Mail after the snapshot

Covers: GM-21
Starts from: `gmail-watch-ready`

| Item | Value |
| --- | --- |
| Seed | `20261028` |
| Persona | Mara, AI off, no model, fixed today 2026-11-13 in Australia/Sydney (R-67) |
| Checklist | `gmail-updates-midway`'s 12 services (D23 `tiny`) |
| New mail | 13 messages in D39's INBOX (`inbox-later`), with Gmail's forwarding headers as the shape check finds them (R-145) |
| Variants | `newer-takeout`: D27 `tiny` exported again, stamped 2026-11-12<br>• It holds D23 `tiny` plus N2, N3, and N6 as Gmail got them<br>• `proton`: no Inbox<br>• Class inboxes: each `straggler-mail` and `inbox-read` class, in `DLPH-D37-`<br>• Fixture inboxes: each `straggle-` fixture, in `DLPH-D37-`<br>• A canary per subject, address, and body (R-21) |
| Markers | `DLPH-D37-`; S1's mail keeps `DLPH-D23-`; a canary in each subject, address, and body (R-21) |

| # | Sender | Mail | Expect (R-146) |
| --- | --- | --- | --- |
| N1 | `mailer.netflix.com` (S1), forwarded | 2 | No proposal: already on the list |
| N2 | `dropbox.com`, forwarded | 1 receipt | Proposed |
| N3 | `parkwise.test`, forwarded | 3 subscriptions; one dated 2026-10-20; the third comes after a dismiss | Proposed once; stays dismissed |
| N4 | `spotify.com`, forwarded | 1 receipt | S12 was added by name with no domains: skipped, no proposal |
| N5 | Ada Brennan, `example.com` | 1 | No proposal: a person |
| N6 | `tidewater-tickets.test` via `sendgrid.net` | 1 order | Proposed as Tidewater, not the platform (R-104) |
| N7 | `oneoff.test`, forwarded | 1, no kind | No proposal: one mail and no kind |
| N8 | `greenleaf-energy.test`, sent straight to the new address | 2 invoices | No proposal: not forwarded |
| N9 | `forwarding-noreply@google.com` | Google's confirmation (R-137) | No proposal from Google's own mail |

### D38. Retire choices

Covers: GM-22, GM-23
Starts from: `gmail-watch-decided`

| Item | Value |
| --- | --- |
| Checklist | 13 services, 8 to do: S1, S3, S4, S8, S9, S11, S12, and N2 |
| Variants | `none-left`: every service handled; `one-left`: only S11 to do<br>• `typical`: D23 `typical` with 120 to do; `proton`<br>• `two-new`: built from `gmail-watch-proposals` with only N3 dismissed<br>• It has 12 services, 7 to do: S1, S3, S4, S8, S9, S11, S12 |
| Pages | Google's Takeout and delete pages open only through the link stand-in (R-91, R-149) |
| Markers | `DLPH-D38-`; no new mail |
