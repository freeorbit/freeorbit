# Shared: size profiles

Each dataset says which profiles it builds. Its manifest gives the exact counts, and a passing run compares against the manifest.

| Profile | Counts | Used by |
| --- | --- | --- |
| `empty` | A valid Takeout skeleton: empty mbox, empty contacts file, no calendar files, 0 services | DS-GM-27 `empty`: the zero summary, and Move and the scan with nothing to do |
| `tiny` | The dataset's hand-written services and mail only (DS-GM-23: 12 services); 4 user labels, 6 contacts, 1 calendar with 12 events, 1 filter | DS-GM-23, DS-GM-27, DS-GM-29, DS-GM-35, DS-GM-36, DS-GM-37; unit and fast runs |
| `small` | 600 messages in 280 threads, 12 user labels, 40 services, 60 contacts in 3 groups, 2 calendars with 150 events, 5 filters; mbox about 40 MB | Default for app runs (DS-GM-27, DS-GM-28) |
| `typical` | 9,000 messages in 3,800 threads, 30 user labels (5 nested), 180 services.<br>• 400 contacts in 8 groups, 4 calendars (own, shared, subscribed, birthdays) with 1,500 events<br>• 15 filters; about 1.2 GB in one part | DS-GM-23, DS-GM-35, DS-GM-36, and DS-GM-37 `typical`: long lists and counts |
| `large` | 60,000 messages, 120 user labels, 600 services, 2,500 contacts, 8 calendars with 10,000 events, 60 filters; about 5 GB in 3 parts of 2 GB or less | DS-GM-27 parts; DS-GM-28 and DS-GM-29 progress and pause |
| `huge` | 250,000 messages, 400 user labels, 1,500 services, 10,000 contacts, 20 calendars with 40,000 events, 200 filters; about 20 GB in 2 GB parts | Opt-in stress with Dariusz; never in the default run |

## Distributions

These apply from `small` up and scale with the profile.

- **Threads.** Length is geometric, with mean 2.4; 1% of threads run past 40 messages.
- **Labels.** Every message is in All mail. Sent 12%, Drafts 0.5%, Spam 3%, Trash 4%, Starred 2%, Important 10%, Unread 15%. Promotions 18%, Social 8%, Updates 15%, Forums 3%. 35% carry a user label and 5% carry three or more. 2% of threads span Inbox and a user label, or Sent and Trash.
- **Senders.** 45% person to person, 55% service mail.
- **MIME.** text/plain only 30%, multipart/alternative 50%, multipart/mixed with attachments 15%, multipart/related 4%, nested message/rfc822 1%.
- **Transfer encodings.** Quoted-printable 40%, base64 35%, 8bit 18%, 7bit 7%.
- **Charsets.** UTF-8 84%, ISO-8859-1 or Windows-1252 8%, ISO-2022-JP or Shift_JIS 3%, KOI8-R 2%, GB2312 or Big5 2%, mislabeled 1%.
- **Attachments.** Log-normal size with median 150 KB; 0.2% are over 20 MB, and one is over 40 MB.
- **Dates.** From 2004-04-01 to 2026-10-28, weighted toward recent years. 1% sit at edges: 1970-01-01, 1999, 2031, and the DST change hours for Sydney (2026-04-05, 2026-10-04), Berlin (2026-03-29, 2026-10-25), and New York (2026-03-08, 2026-11-01).
- **Canaries.** Every body holds `DLPH-CANARY-BODY-<n>`, and every attachment holds `DLPH-CANARY-ATT-<n>`, inside the dataset's own marker range (R-GM-29).
