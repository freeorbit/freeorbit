# De-Google Gmail test data

Written blind from the overview, stories, flows, and [test-data-rules.md](test-data-rules.md) on 2026-10-28. Process: [test-data.md](../../process/test-data.md).

Status: draft, awaiting Ken's review. Refreshed 2026-10-28 after the rules were reviewed.

The main input is a Google Takeout archive the user downloads. It holds mail as mbox with Gmail labels, contacts as vCard, and calendars as iCal. The power-user variant reads the same mailbox through read-only IMAP with an app password. Some stories still say "connect Gmail". In this spec, "connect" means "load a Takeout archive", or "connect by IMAP" for the variant. Each dataset says which door it uses.

## Sources

- [RFC 4155](https://www.rfc-editor.org/rfc/rfc4155): the mbox format.
- [RFC 5322](https://www.rfc-editor.org/rfc/rfc5322): message headers.
- [RFC 2045](https://www.rfc-editor.org/rfc/rfc2045) to 2049: MIME.
- [RFC 2047](https://www.rfc-editor.org/rfc/rfc2047): encoded words in headers.
- [RFC 2369](https://www.rfc-editor.org/rfc/rfc2369) and [RFC 2919](https://www.rfc-editor.org/rfc/rfc2919): list headers.
- [RFC 8058](https://www.rfc-editor.org/rfc/rfc8058): one-click unsubscribe.
- [RFC 2426](https://www.rfc-editor.org/rfc/rfc2426) and [RFC 6350](https://www.rfc-editor.org/rfc/rfc6350): vCard 3.0 and 4.0.
- [RFC 5545](https://www.rfc-editor.org/rfc/rfc5545): iCalendar.
- [RFC 9051](https://www.rfc-editor.org/rfc/rfc9051), with RFC 3501 as the floor, and [RFC 6154](https://www.rfc-editor.org/rfc/rfc6154): IMAP4rev2 and special-use folders.
- [RFC 6409](https://www.rfc-editor.org/rfc/rfc6409) and [RFC 5321](https://www.rfc-editor.org/rfc/rfc5321): mail submission and SMTP.
- [RFC 6352](https://www.rfc-editor.org/rfc/rfc6352) and [RFC 4791](https://www.rfc-editor.org/rfc/rfc4791): CardDAV and CalDAV.
- [RFC 2606](https://www.rfc-editor.org/rfc/rfc2606) and [RFC 6761](https://www.rfc-editor.org/rfc/rfc6761): reserved names.
- Google, [Download your Google data](https://support.google.com/accounts/answer/3024190) (Takeout).
- Google, [Gmail IMAP extensions](https://developers.google.com/gmail/imap/imap-extensions).
- Google, [Sign in with app passwords](https://support.google.com/accounts/answer/185833).
- Google, [Automatically forward Gmail messages](https://support.google.com/mail/answer/10957).
- NANP fictional numbers 555-0100 to 0199, and [Ofcom drama numbers](https://www.ofcom.org.uk/phones-and-broadband/phone-numbers/numbers-for-drama).

Several things are not fully documented in public. These are left to Ken's shape check: Takeout file and folder names, the split-part naming, the mbox `From ` line shape, the quoting in `X-Gmail-Labels`, and where filters live.

## Personas

All names are invented. Every address uses a reserved domain, following the placeholders in [test-data-rules.md](test-data-rules.md).

| Persona | Role | Old address | New address | Settings |
| --- | --- | --- | --- | --- |
| Mara Lindqvist | Everyday user, main persona. About 15 years of mail, one Takeout archive. Lives in Australia/Sydney. | `mara.lindqvist@gmail.test` | `mara.lindqvist@newmail.example.net` | Advanced off, AI off |
| Tomás Okafor | Power user. Owns a domain, uses IMAP with an app password, exports the checklist. Lives in Europe/Berlin. | `tomas.okafor@gmail.test` | `tomas@okafor.example.org`, alias `mail@okafor.example.org` | Advanced on, AI off. One state has AI on. |
| Ines Varga | Nearly empty account: a few messages, no contacts, no calendar. | `ines.varga@gmail.test` | `ines.varga@newmail.example.net` | Advanced off, AI off |
| Dariusz Wren | Very large account, used for stress runs only. Lives in America/New_York. | `dariusz.wren@gmail.test` | `dariusz.wren@newmail.example.net` | Advanced on, AI off |

The contact name list mixes scripts and lengths. It always includes these entries:

- ASCII: Ada Brennan.
- Accented Latin: Zoë Ñúñez-Gómez.
- Cyrillic: Анна Петрова.
- CJK: 山田 花子.
- Arabic: ليلى حداد.
- A single word: Moonbeam.
- A very long name: Maximiliana Theodora von Achternbusch-Pfeilschifter.

Personal contacts use `@example.com`, `@example.org`, or `@example.net`. Work contacts use `@acme-widgets.test` and `@northwind-logistics.test`.

The default seed is `20261028`. Every dataset and profile below is produced from that seed unless a fixture says otherwise. The same seed and profile give the same archive bytes, including file timestamps inside the archive.

## Size profiles

| Profile | Counts | Use |
| --- | --- | --- |
| `empty` | Valid Takeout skeleton. Empty mbox, empty contacts file, no calendar files. 0 services. | GM-02 zero summary, GM-07 to GM-09 with nothing to move, GM-13 scan with no results. |
| `tiny` | 25 messages, 4 user labels, 8 services (one per category except Unsorted), 6 contacts, 1 calendar with 12 events, 1 filter. | Unit tests and fast fixture runs. |
| `small` | 600 messages in 280 threads, 12 user labels, 40 services, 60 contacts in 3 groups, 2 calendars with 150 events, 5 filters. Mbox about 40 MB. | Default for app-testing scenarios. |
| `typical` | 9,000 messages in 3,800 threads, 30 user labels (5 nested), 180 services, 400 contacts in 8 groups, 4 calendars (own, shared, subscribed, birthdays) with 1,500 events, 15 filters. Mbox about 1.2 GB. One archive part. | Mara's main run. Counts and categorization checks. |
| `large` | 60,000 messages, 120 user labels, 600 services, 2,500 contacts, 8 calendars with 10,000 events, 60 filters. Mbox about 5 GB, split into 3 parts of 2 GB or less. | Progress, pause and resume, split archives, retry mid-folder. |
| `huge` | 250,000 messages, 400 user labels, 1,500 services, 10,000 contacts, 20 calendars with 40,000 events, 200 filters. Mbox about 20 GB, split into 2 GB parts. | Opt-in stress run only. Never part of the default test run. |

These distributions apply to `small` and up, and scale with the profile:

- **Thread length.** Geometric, mean 2.4. 1% of threads have more than 40 messages.
- **Labels.** Every message has the All mail membership. The other shares are: Sent 12%, Drafts 0.5%, Spam 3%, Trash 4%, Starred 2%, Important 10%. Category labels: Promotions 18%, Social 8%, Updates 15%, Forums 3%. 35% of messages carry at least one user label, and 5% carry three or more. 2% of threads span both Inbox and a user label, or both Sent and Trash.
- **Senders.** 45% of messages are person-to-person, from or to contacts and some non-contacts. 55% are service mail.
- **MIME.** text/plain only 30%, multipart/alternative 50%, multipart/mixed with attachments 15%, multipart/related with inline images 4%, nested message/rfc822 1%.
- **Transfer encodings.** Quoted-printable 40%, base64 35%, 8bit 18%, 7bit 7%.
- **Charsets.** UTF-8 84%, ISO-8859-1 or Windows-1252 8%, ISO-2022-JP or Shift_JIS 3%, KOI8-R 2%, GB2312 or Big5 2%, mislabeled 1%.
- **Attachments.** Log-normal size, median 150 KB. 0.2% are over 20 MB, and one is over 40 MB.
- **Dates.** From 2004-04-01 to 2026-10-28, weighted toward recent years. 1% sit at edges: 1970-01-01, 1999, a future date in 2031, and times inside the DST change hours for Sydney (2026-04-05 and 2026-10-04), Berlin (2026-03-29 and 2026-10-25), and New York (2026-03-08 and 2026-11-01).
- **Canaries.** Every body holds `DLPH-CANARY-BODY-<n>`. Every attachment holds `DLPH-CANARY-ATT-<n>`.

## Datasets

Each generated dataset comes with a ground-truth manifest. The manifest holds:

- the expected counts for messages, threads, labels, contacts, calendars, and events;
- the expected services, each with a category and the kinds of mail that match;
- the expected filters and labels.

The generator writes the manifest from the seed. Passing runs compare against it.

### D01. Takeout archive, main path

Covers: GM-01 (all lines, Takeout door), GM-02, GM-07, GM-08, GM-09, GM-10.

**What it holds.** Mara's archive at `typical` size, as a `.zip`. It holds three parts:

- mail as one mbox for all mail, including Spam and Trash, with `X-Gmail-Labels`, `X-GM-THRID`, and an RFC 4155 `From ` line on each message;
- contacts as a vCard 3.0 file, with groups;
- four `.ics` calendars.

The folder layout follows Takeout's `Takeout/Mail/`, `Takeout/Contacts/`, and `Takeout/Calendar/`, pending the shape check. A `small` copy is used for app-testing.

**A passing run shows:**

- Loading the archive does not change it. The file hash is the same before and after.
- The read-only statement names what is read: messages, contacts, and calendars.
- The summary matches the manifest's mailbox size, contact count, and calendar count. The service estimate is labeled as an estimate.
- The folder list for GM-07 matches the manifest's labels.
- Copy counts in GM-10 match the manifest when nothing is excluded.
- Excluding one user label lowers the expected count by exactly the manifest's figure for that label.
- Cancelling at the load step leaves no checklist and no copied mail.

### D02. Archive packaging variants

Covers: GM-01, GM-02, GM-25.

**What it holds.** The same logical mailbox as D01 `small`, packaged five ways:

- a single `.zip`;
- a single `.tgz`;
- a `large` mailbox split into 3 numbered `.zip` parts;
- the 3 parts given in a shuffled order;
- a bare mbox file pulled out of the archive, for GM-25.

Part names follow Takeout's numbered-part shape, pending the shape check.

**A passing run shows:**

- Every packaging gives the same counts as the manifest.
- GM-25 shows the bare mbox's file name and size before import.
- The split archive is accepted only when all parts are present.

### D03. Partial Takeout selections

Covers: GM-02, GM-08, GM-09, GM-19, GM-25.

**What it holds.** Four archives of Mara's `small` data:

- mail only, with no Contacts or Calendar folder;
- contacts and calendar, with no Mail folder;
- mail and contacts, with no calendar;
- everything, but with zero calendars, because the folder exists and is empty.

**A passing run shows:**

- The summary says plainly what is missing. It does not show a zero as if the item had been counted.
- The user can skip contacts or calendars and still continue.
- With contacts skipped, GM-19 lists contacts from the archive.
- An archive with no mail says what the mail move cannot do yet.

### D04. Service-mail corpus

Covers: GM-02 (estimate), GM-13, GM-14, GM-15, GM-21, GM-28.

**What it holds.** The service mail inside D01, also available on its own at each profile size. Each service sends a mix of these kinds of mail:

| Kind | Share of services |
| --- | --- |
| Sign-up | 60% |
| Welcome | 45% |
| Receipt or order | 35% |
| Password reset | 20% |
| Newsletter | 40% |
| Security alert | 10% |
| Plain notification | 30% |

**How services are spread across categories:**

| Category | Share | Example services |
| --- | --- | --- |
| Shopping | 25% | `amazon.com`, `etsy-lane.test` |
| Newsletters | 18% | `substack.com`, `the-weekly-fern.test` |
| Subscriptions | 15% | `netflix.com`, `spotify.com`, `cloudbox-storage.test` |
| Social | 10% | `facebookmail.com`, `linkedin.com`, `pinecone-social.test` |
| Finance | 8% | `paypal.com`, `first-harbor-bank.test` |
| Work | 7% | `github.com`, `acme-widgets.test` sending as a service |
| Government | 4% | `city-permits.gov.test`, `tax-office.gov.test` |
| Health | 4% | `greenleaf-clinic.test`, `bluepeak-pharmacy.test` |
| Unsorted | 9% | Invented services with no clear signal |

About 40% of services use real public domains and 60% use `.test` domains.

**How services and their senders vary:**

- **Volume per service.** Messages per service are Zipf-like, from 1 to 400. 12% of services have exactly one message.
- **Sender shape.**
  - 15% send from subdomains, such as `noreply.github.com` or `mail.first-harbor-bank.test`.
  - 10% send through a platform in `Return-Path` or `Sender`, such as `sendgrid.net` or `mailchimp.com`.
  - 5% changed sender domain partway through their history.
  - 3% use a display name that differs from the domain.
- **Newsletter headers.**
  - 70% of newsletters carry `List-Id` and `List-Unsubscribe`.
  - 30% of newsletters also carry `List-Unsubscribe-Post`.
  - 10% of newsletters carry no list headers at all.
- **Language.** 8% of service mail is not in English. German, Japanese, and Spanish are each represented.
- **Mail that should not count as a service:**
  - person-to-person mail;
  - a contact who sends an invoice by hand;
  - mail from `accounts.google.com`, which is handled as Google system mail.

The manifest records which of these must not become a service. The expected kind and category are only in the manifest. No header in the mail gives them away.

Bodies hold account details only in placeholder form:

- order ids `TEST-<digits>`;
- card `…4242`;
- member ids `TEST-<digits>`;
- one-time codes of six seeded digits.

**A passing run shows:**

- The scan finds the manifest's services, within a recall the manifest states.
- No service that must not count becomes a service.
- Each row shows the kind of mail that matched, which GM-28 depends on with AI off.
- The suggested order puts Finance, Government, and Health ahead of Newsletters and Shopping, and is labeled as a suggestion.
- Pausing the scan halfway keeps every service found so far.

### D05. Labels and filters

Covers: GM-07 (folder list and exclude), GM-12.

**What it holds.** Mara's `typical` labels:

- the system labels: Inbox, Sent, Drafts, Spam, Trash, Important, Starred, Unread, Opened, Archived, Chat, and the four Category labels;
- 30 user labels, including nesting with `/`, a label with a comma, a quoted label, an emoji label, an Arabic label, and a 225-character label.

Filters come in the Atom XML shape Gmail exports, pending the shape check of where Takeout puts them:

- filters by sender, by a `.test` contact address, by subject, and by `has:attachment`;
- one filter that forwards to `old.forward@example.org`;
- one filter that points at a deleted label;
- one filter with non-ASCII criteria.

**A passing run shows:**

- The GM-07 folder list makes a clear choice about which system labels are folders. The manifest holds the expected list once that is decided (see Gaps).
- GM-12 lists every filter and label, and nothing is recreated.
- The "recreate myself" and "ignore" marks survive pause and restart.

### D06. Contacts

Covers: GM-08, GM-10 (contacts), GM-19.

**What it holds.** vCard 3.0 contacts for each profile:

| Trait | Share of contacts |
| --- | --- |
| Two or more EMAIL entries | 30% |
| No EMAIL | 10% |
| A TEL in the fictional ranges | 40% |
| An invented street address in a real city | 15% |
| A birthday | 10% |
| An embedded PHOTO | 5% |
| A NOTE | 5% |
| Google `X-` properties | 2% |

Groups are expressed as CATEGORIES. All names from the mixed-script list appear. 1% are near-duplicates: the same name with a different email.

**A passing run shows:**

- The count shown before the copy matches the manifest.
- Skipping contacts is allowed.
- A failure halfway can be retried without wiping contacts already copied.
- GM-19 lists contacts with a usable email.
- Contacts with no email are not selectable, or are shown as unreachable (see Gaps).

### D07. Calendars

Covers: GM-09, GM-10 (calendars).

**What it holds.** Four `.ics` files for Mara:

- **"Mara Lindqvist"**, her own calendar, in Australia/Sydney with VTIMEZONE.
- **"Family"**, shared, with attendees at `example.org`.
- **"Public holidays (synthetic)"**, a subscribed calendar from an invented `.test` source.
- **"Birthdays"**.

The events include:

- all-day and multi-day events;
- floating times and UTC times;
- weekly RRULE events with EXDATE and with RECURRENCE-ID overrides;
- an unbounded RRULE;
- VALARM reminders;
- locations in real cities;
- 80-character folded description lines;
- an event exactly in the Sydney DST gap on 2026-10-04 at 02:30;
- one event with no SUMMARY.

**A passing run shows:**

- The calendar count and event count match the manifest.
- Excluding one calendar lowers the count by its manifest figure.
- A failed calendar can be retried.
- The source archive is unchanged.

### D08. Fake new mailbox (IMAP target)

Covers: GM-07, GM-10, GM-25.

**What it holds.** A local fake IMAP server for `mara.lindqvist@newmail.example.net`. It starts empty, apart from its own default folders, and it accepts APPEND under RFC 9051. It has these switchable faults:

- the quota fills at 70% of the mail;
- a folder-name clash: "Sent" already exists, and "Archive" is a special-use folder;
- the connection drops halfway through the third folder;
- one message is rejected as too large;
- authentication fails.

A matching fake CardDAV and CalDAV endpoint covers contacts and calendars. It has the same fault switches: drop, reject, and quota.

**A passing run shows:**

- A failed folder is marked failed and the other folders stay copied.
- A retry copies only what is missing, with no duplicates on the new side.
- Flags and internal dates are kept.
- The GM-10 counts state the difference in plain words.

### D09. Forwarding confirmation and stragglers

Covers: GM-11, GM-21.

**What it holds.** Mail delivered to the fake new mailbox:

- **Google's forwarding-confirmation mail.** The real public sender domain is allowed for this mail. The subject and body follow the shape in the help page, with a seeded six-digit code, in English and in German.
- **Straggler mail sent to `mara.lindqvist@gmail.test` after forwarding started.** It carries forwarding headers such as `Delivered-To` and `X-Forwarded-To`. Over 30 simulated days it is a mix of:
  - mail from a service already on the checklist;
  - mail from two new services, one real and one `.test`;
  - a second message from a service the user already dismissed;
  - personal mail.

**A passing run shows:**

- The steps say when Google will send the confirmation.
- Only the new services are proposed.
- A dismissed service stays dismissed.
- Personal mail proposes nothing.
- An accepted proposal gets the GM-17 statuses.

### D10. Checklist states

Covers: GM-16, GM-17, GM-18, GM-27.

**What it holds.** Checklists built from D04 for `small` and `large`. The statuses are spread as:

| Status | Share of rows |
| --- | --- |
| To do | 45% |
| Done | 25% |
| Skipped | 10% |
| Delete account instead | 10% |
| Unsubscribe | 10% |

- 20% of rows have no link, no instructions, or neither.
- 5% of rows were moved by the user to another category.
- The user has set their own order.

**A passing run shows:**

- The progress counts match the manifest for each status.
- Filtering by status or by category returns exactly the manifest rows.
- Rows with no guide say so and can still take a status.
- Statuses survive restart.
- The export holds service, category, status, and whether instructions existed. It holds no body canary and no secret canary.

### D11. Notification recipients and fake SMTP

Covers: GM-19, GM-20, GM-30 (AI-off path).

**What it holds.** The recipient sets come from D06:

- none selected;
- 1 selected;
- 12 selected, including mixed-script names and a contact with two emails;
- 500 selected.

The template is filled with Mara's old and new addresses. A local fake SMTP submission server has these modes:

- all accepted;
- 2 recipients rejected with 550;
- 1 recipient temporarily failing with 451;
- authentication fails with 535;
- the connection drops after 3 of 12 recipients.

**A passing run shows:**

- Nothing is sent before the user confirms.
- The confirmation shows the recipient count.
- The failed recipients are listed and only those are retried.
- Recipients that were sent are not sent again.
- An edited subject with an emoji and an Arabic body are sent intact.
- Selecting none finishes the phase.

### D12. Questionnaire answer sets

Covers: GM-03, GM-04, GM-05 (AI-off path).

**What it holds.** Answer sets for the five topics: privacy, price, own domain, encryption, and storage. There are five sets:

- all skipped;
- all answered;
- only price answered;
- answers that point different ways, such as "free" together with "large storage";
- answers changed after the mail copy.

The provider rows themselves come from the app's landscape snapshot, not from this spec.

**A passing run shows:**

- Every set shows every provider.
- Skipped topics are not treated as a "no".
- Answers sort or badge the list and never hide a provider.
- Nothing is selected for the user.
- Changing answers after the copy leaves the copied mail in place.

### D13. New-address inputs

Covers: GM-06, GM-24.

**What it holds.** Inputs for the new-address field.

Accepted:

- `mara.lindqvist@newmail.example.net`;
- an uppercase version of the same;
- `mara.lindqvist+move@newmail.example.net`;
- a 64-character local part;
- `tomas@okafor.example.org` with advanced mode on.

Refused:

- the old address `mara.lindqvist@gmail.test`;
- an address with no `@`;
- an address with leading or trailing spaces, unless they are trimmed (see Gaps);
- a 65-character local part;
- `user@localhost`.

Unclear:

- an IDN domain written in Unicode and the same domain in `xn--` form.

**A passing run shows:**

- Each input gets the expected accept or refuse result, and refused inputs keep the user on the address step.
- With advanced mode on, the own-domain address fills in the GM-03 own-domain answer, and the user can still change it.

### D14. IMAP source variant

Covers: GM-01 (IMAP door), GM-26.

**What it holds.** A local fake Gmail IMAP server for `tomas.okafor@gmail.test`. It serves the same logical mailbox as D01 `small` from the same seed:

- the `[Gmail]/` special folders with RFC 6154 flags;
- `X-GM-LABELS`, `X-GM-MSGID`, and `X-GM-THRID`;
- an older `[Google Mail]/` folder-name variant.

The app password is `fake fake test pass`, and the rotation value is `zzzz yyyy xxxx wwww`. Each is recorded with `DLPH-CANARY-SECRET-<n>`. The server rejects every write command, including STORE, APPEND, EXPUNGE, COPY, MOVE, and CREATE, and logs any it receives. Its modes are:

- the wrong password;
- the password with its spaces removed;
- IMAP disabled;
- a dropped connection mid-fetch;
- the TLS certificate is self-signed and must be refused unless the test trusts it.

**A passing run shows:**

- The counts match D01, so the two doors agree.
- The server logs no write command.
- The password is never shown again after it is saved.
- Forgetting the password clears it.
- No secret canary appears in an export, a backup, or a log.

### D15. Retire

Covers: GM-22, GM-23.

**What it holds.** No new mail data. The journey states `gmail-retire-ready`, `gmail-finished-dormant`, and `gmail-finished-deleted` are built on D01 `small` and D10.

**A passing run shows:**

- The Takeout walk-through lists what is not backed up.
- Skipping the backup needs the stated confirmation.
- Delete shows the Google account warning and needs a confirmation.
- Stopping at the confirmation leaves the user dormant.
- Both choices can finish the journey.
- No call is made that deletes anything at Google.

### D16. Assistant inputs

Covers: GM-05, GM-28, GM-29, GM-30.

**What it holds.** What the assistant would be shown, for each story:

| Story | Input |
| --- | --- |
| GM-05 | One provider row from the snapshot plus the D12 answers |
| GM-28 | One D04 row: service, category, and matched kind |
| GM-29 | One D10 row with its instructions, plus one row with none |
| GM-30 | The two addresses and the current template body |

A stub assistant echoes its input, so no model is needed.

**A passing run shows:**

- The prompt holds only those fields.
- The prompt holds no body, attachment, or secret canary.
- The category, status, and selection do not change unless the user acts.
- Turning AI off returns to the same row or body.

## Edge-case fixtures

Fixtures are small and hand-written. Each one uses the placeholder rules.

| Fixture | What is wrong or unusual | Covers |
| --- | --- | --- |
| `takeout-truncated` | Zip cut off halfway through the mbox, like a download that stopped | GM-01, GM-25 |
| `takeout-split-missing-part` | Part 2 of 3 is missing | GM-01, GM-25 |
| `takeout-not-takeout` | A valid zip of unrelated files with no Takeout folder | GM-01 |
| `takeout-no-mail-folder` | Takeout with only Drive-like folders | GM-02, GM-25 |
| `takeout-localized` | Folder and mbox names in a non-English account language, with placeholder names until the shape check | GM-01, GM-02 |
| `takeout-path-traversal` | A zip entry named `../../outside.txt` | GM-01 |
| `takeout-zip64` | An archive part over 4 GB, using zip64 | GM-25 |
| `mbox-empty` | A zero-byte mbox inside a valid archive | GM-02, GM-07 |
| `mbox-no-trailing-newline` | The last message has no final newline | GM-07, GM-10 |
| `mbox-from-quoting` | Body lines start with `From ` and `>From `, in mboxrd style | GM-07, GM-10 |
| `mbox-mixed-line-endings` | CRLF and LF in the same file | GM-07 |
| `mbox-bad-separator` | A `From ` line with an unreadable date, and one message with no separator before it | GM-07, GM-10 |
| `mbox-duplicates` | The same message twice, byte for byte, and two different messages sharing one Message-ID | GM-10 |
| `msg-no-labels` | A message with no `X-Gmail-Labels` header | GM-07 |
| `msg-spam-trash-only` | Messages only in Spam or only in Trash | GM-07, GM-13 |
| `labels-tricky` | A quoted label with a comma, `a/b/c` nesting, an emoji, Arabic, a 225-character label, a user label named like a system label with a trailing space, and an empty label entry | GM-07, GM-12 |
| `thread-across-folders` | One `X-GM-THRID` spread over Inbox, Sent, a user label, and Trash | GM-07, GM-10 |
| `hdr-encoded-words` | RFC 2047 words with an unknown charset, a broken base64 encoded word, mixed B and Q encodings, and raw 8-bit bytes in Subject | GM-07, GM-13 |
| `charset-mislabeled` | Declared UTF-8, but the bytes are Windows-1252 | GM-07, GM-13 |
| `mime-deep` | message/rfc822 nested five deep, and a multipart with no closing boundary | GM-07 |
| `msg-giant` | One message with a 45 MB attachment | GM-07 |
| `date-edges` | No Date header, 1970-01-01, 2031-01-01, a zone of `+2500`, and a time in a DST gap | GM-07, GM-13 |
| `svc-no-list-headers` | A newsletter with no List-Id or List-Unsubscribe | GM-13 |
| `svc-via-platform` | A service whose From is its own domain, with Return-Path at `sendgrid.net` | GM-14 |
| `svc-domain-change` | A `.test` service that moved from `old-brand.test` to `new-brand.test` | GM-14 |
| `svc-reset-only` | A service with only a password reset message | GM-13 |
| `svc-non-english` | Sign-up mail in German and Japanese | GM-13 |
| `svc-false-receipt` | A contact sends "Invoice TEST-0042" by hand. It must not become a service. | GM-13, GM-14 |
| `svc-google-system` | Security alerts from `accounts.google.com` | GM-13 |
| `vcard-21` | A vCard 2.1 card with quoted-printable fields | GM-08 |
| `vcard-40` | A vCard 4.0 card | GM-08 |
| `vcard-folded` | Lines folded inside a multibyte UTF-8 character | GM-08 |
| `vcard-no-email-no-name` | One card with no EMAIL, and one card with no FN or N | GM-08, GM-19 |
| `vcard-photo-large` | A 3 MB base64 PHOTO | GM-08 |
| `vcard-dup` | Two cards with the same name and email | GM-08, GM-10 |
| `ics-no-summary` | An event with no SUMMARY | GM-09 |
| `ics-missing-vtimezone` | A TZID referenced but no VTIMEZONE given | GM-09 |
| `ics-recurrence-overrides` | RRULE with EXDATE, plus a moved instance through RECURRENCE-ID | GM-09, GM-10 |
| `ics-dst-gap` | An event at 02:30 on 2026-10-04 in Australia/Sydney | GM-09 |
| `ics-empty` | A calendar with a VCALENDAR wrapper and no events | GM-09, GM-10 |
| `ics-subscribed` | A read-only subscribed calendar from a `.test` source | GM-09 |
| `filters-empty` | A filters file with no entries | GM-12 |
| `filters-deleted-label` | A filter pointing at a label that no longer exists | GM-12 |
| `addr-inputs` | The D13 accepted, refused, and unclear inputs | GM-06, GM-24 |
| `fwd-confirm-twice` | The confirmation mail arrives twice, with different codes | GM-11 |
| `fwd-confirm-never` | No confirmation mail ever arrives | GM-11 |
| `straggler-dismissed-again` | A second message from a dismissed service | GM-21 |
| `smtp-partial` | 2 recipients get 550, 1 gets 451, and the rest are accepted | GM-20 |
| `imap-target-faults` | Quota full, a folder clash, a dropped connection mid-folder, and one rejected message | GM-07, GM-10 |
| `imap-source-auth` | Wrong app password, IMAP disabled, and a write command attempted | GM-26 |
| `checklist-empty` | A scan found no services | GM-16, GM-18, GM-27 |
| `export-canary` | A checklist built over bodies and a stored secret, all carrying canaries | GM-26, GM-27 |

## Journey states

Every state starts from an empty data folder. Unless a row says otherwise, the user is Mara, advanced mode is off, AI is off, and no model is downloaded.

| State | What is already done |
| --- | --- |
| `gmail-fresh` | The plugin is installed and on. Nothing is connected or loaded, and the journey has not started. |
| `gmail-prepare-started` | The journey has started and was left on the Prepare part. The Takeout instructions and the load step are shown. No archive is loaded yet, and there is no checklist and no copied mail. Prepare is assumed to cover Assess through Set up (see Gaps). |
| `gmail-assessed` | D01 `small` is loaded and the summary is shown. The user has not yet chosen to continue. |
| `gmail-stopped-after-assess` | The user stopped at the summary and asked for the plugin's copy to be deleted (GM-02, APP-08). |
| `gmail-provider-chosen` | D12 "only price" answers are saved and one provider is picked. The setup guide is open. |
| `gmail-setup-paused` | The user is on the setup step with no new address entered (GM-06 pause and resume). |
| `gmail-move-ready` | The new address is accepted, and the folder, contact, and calendar choices are shown. One user label is excluded. |
| `gmail-move-paused` | The mail copy is paused partway through the third folder, against D08 (APP-10, APP-11). |
| `gmail-move-folder-failed` | One folder is marked failed after the D08 drop. The other folders are copied. |
| `gmail-move-mismatch` | The GM-10 counts differ because of `mbox-duplicates`. The user has not acknowledged yet. |
| `gmail-forwarding-pending` | A forwarding address was added, and the confirmation is waiting in D09. Keep-a-copy is at its default. |
| `gmail-filters-reviewed` | The D05 filters and labels are shown, with half marked. |
| `gmail-scan-partial` | The D04 scan was paused at 50%, and the services found so far are kept. |
| `gmail-checklist-mixed` | D10 `small` statuses, with two user category moves and a custom order. |
| `gmail-notify-partial-fail` | 12 recipients, with the template edited. The send ended with the `smtp-partial` failures. |
| `gmail-monitor-proposals` | Monitor is active, with the D09 stragglers: two proposals pending and one dismissed. |
| `gmail-retire-ready` | Monitor is left. The user is on the Takeout backup step. |
| `gmail-finished-dormant` | The backup is marked done, dormant is chosen, and the journey is finished. |
| `gmail-finished-deleted` | The backup is skipped with confirmation, delete is confirmed, and the journey is finished. |
| `gmail-empty-account` | Ines, with the `empty` profile loaded and the summary shown. |
| `gmail-advanced-imap` | Tomás, advanced mode on, connected by D14 with the app password saved. The summary is shown. |
| `gmail-advanced-own-domain` | Tomás, at setup, with `tomas@okafor.example.org` entered. The GM-03 own-domain answer is filled in. |
| `gmail-advanced-mbox-import` | Tomás, at the mail move, with a bare mbox from D02 picked. Its file name and size are shown. |
| `gmail-ai-on-checklist` | Same as `gmail-checklist-mixed`, with AI on in app settings and the D16 stub assistant. |

## Gaps

- **Prepare.** The stories and flows never name a "Prepare" part. I assumed it covers Assess, Choose provider, and Set up. I also assumed `gmail-prepare-started` stops before any archive is loaded. If Prepare means something else, the state needs redefining.
- **Takeout as the default input.** The stories say "connect Gmail" for the default path, and treat Takeout mbox import as an advanced door (GM-25). With Takeout as the everyday input, the GM-01 acceptance lines (read-only, disconnect, failed connect) read as "load, forget, failed load". GM-25 would then overlap the default path. Neither the stories nor the flows decide this.
- **Assess and Discover without a live connection.** GM-25 says those phases "say what they cannot do yet" without a live connection. With Takeout as the main input, they can run from the archive. Which is right decides whether D04 is scanned from the archive or from IMAP.
- **Forwarding with Takeout only.** GM-11 needs a change in Gmail settings, which the plugin cannot read from an archive. The data only covers what arrives at the new address (D09). It cannot cover checking that forwarding is on at Google.
- **Where Monitor's mail comes from.** GM-21 says "mail that still arrives at Gmail". With Takeout only, the plugin sees forwarded mail at the new address. The alternative is a later Takeout or IMAP. D09 assumes forwarded mail at the new mailbox.
- **Which labels count as folders.** GM-07 does not say. It is unclear whether All mail, Important, Unread, the Category labels, Spam, and Trash are offered, or whether they are copied by default.
- **How counts work with labels.** GM-10 does not say whether a message with three labels counts once or three times on each side. It also does not say how exact duplicates count.
- **Service estimate tolerance.** GM-02 says the service count is an estimate. Nothing sets how close it must be to the manifest.
- **Filters in Takeout.** It is unclear whether Takeout includes filters at all, or whether the user exports them separately. GM-12 data waits on the shape check.
- **Contacts without an email.** It is unclear whether GM-19 hides them or shows them as unreachable.
- **Address rules.** GM-06 says "looks usable" without rules. It does not cover trimming, IDN domains, plus-addresses, or re-entering the old address.
- **A second archive.** Nothing says what happens when the user loads a newer Takeout later, such as for GM-22 or a fresh start, and whether rows merge or are replaced.
- **Export format.** The GM-27 format is not set. D10 checks content only.
- **Provider rows.** GM-04 rows come from the landscape snapshot, which is app content. This spec does not supply them.
