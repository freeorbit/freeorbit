# Discover and categorize: scan faults

GM-13 is high risk (outside input). Reach for each: stored in `gmail-discover-ready`, scan, unless the row says otherwise.

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `sweep-encoded-kind` | Kind words in RFC 2047 B and Q words, UTF-8 and ISO-8859-1, folded | Kind found | GM-13 | R-46 | stored in `gmail-discover-ready`, scan |
| `sweep-foreign-kind` | "Ihre Rechnung", "領収書", "Счёт" | No kind: kind words are English only | GM-13 | R-46 | stored in `gmail-discover-ready`, scan |
| `sweep-display-spoof` | From "Northbank" <alerts@not-northbank.test>, 2 receipts | Its own row, not joined to S2 | GM-13 | R-34 | stored in `gmail-discover-ready`, scan |
| `sweep-confusable` | `nοrthbank.test` with a Greek omicron, as U-label and A-label | One row of its own, not S2 | GM-13 | R-56 | stored in `gmail-discover-ready`, scan |
| `sweep-shared-suffix` | Receipts from `alpha-bakery.github.io` and `beta-tools.github.io` | Two rows, neither one GitHub | GM-13 | R-56 | stored in `gmail-discover-ready`, scan |
| `sweep-platform-alone` | From `noreply@sendgrid.net`, naming no other organization | No row; the platform list is the app's | GM-13 | R-104 | stored in `gmail-discover-ready`, scan |
| `sweep-catalog-address` | Fixture v1 lists `notices@govmail-shared.test` under S3 | Joins S3 as Government; another address on that domain stays apart | GM-13, GM-14 | R-41 | unit, scan |
| `sweep-missing-headers` | No From, a group-syntax From, obsolete forms (RFC 5322 §4), Sender only | Scan completes; rows per the manifest | GM-13 | R-46 | stored in `gmail-discover-ready`, scan |
| `sweep-bad-dates` | Date missing, unparseable, 1970-01-01, 2031 | Scan completes; those mails count, and add no year | GM-13 | R-49 | date at `gmail-discover-ready`, scan |
| `sweep-year-edge` | F1's mail at 2009-12-31T14:00Z | First year 2010 | GM-13 | R-67 | date at `gmail-discover-ready`, scan |
| `sweep-dup-ids` | One message stored twice with one Message-ID | Counted twice in a Takeout, once over IMAP | GM-13 | R-45 | stored in `gmail-discover-ready`, scan |
| `sweep-huge-header` | 1 MB of headers, 5,000 Received lines, 64 KB subject | Scanned without a stall; no subject shown | GM-13 | R-21 | stored in `gmail-discover-ready`, scan |
| `sweep-big-org` | One organization with 20,000 messages in `large` | One row with the exact count | GM-13 | R-102 | stored in `gmail-discover-ready`, scan |
| `sweep-bad-charset` | Raw 8-bit and a wrong charset in Subject and From | Completes; ASCII kind words still found | GM-13 | R-46 | stored in `gmail-discover-ready`, scan |
| `sweep-truncated` | The last message cut mid-header | Earlier rows kept; scan completes | GM-13 | R-45 | stored in `gmail-discover-ready`, scan |
| `sweep-kill-resume` | Hard quit at half, then restart | Rows kept; after resume, counts equal the manifest | GM-13 | R-38 | stored in `gmail-discover-paused`, quit and restart |
| `sweep-own-mail` | Mail from Mara to herself and to her new address | No row | GM-13 | R-19 | stored in `gmail-discover-ready`, scan |
| `sweep-sent-mixed` | One sent mail: To a contact, Cc `bookings@harbourview-lettings.test`, Bcc Zoë | F8 gains one; no personal row | GM-13 | | stored in `gmail-discover-ready`, scan |
| `sweep-list-forms` | List-Id only, List-Unsubscribe only, List-Post only | Each counts as list headers | GM-13 | R-48 | stored in `gmail-discover-ready`, scan |
| `sweep-label-only` | Promotions label on 3 mails from one organization, no kind | A row by repetition, as F7; no kind from the label | GM-13, GM-14 | R-47 | stored in `gmail-discover-ready`, scan |
