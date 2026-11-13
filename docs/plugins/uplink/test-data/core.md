# Uplink test data: core

The rules and spec every area shares. Rules the test-data designer follows for this plugin, on top of the generic rules. Drafted blind from the overview and stories on 2026-10-28. Process: [test-data-process.md](../../../workflow/test-data-process.md).

Status: reviewed by Ken on 2026-10-28.

## Rules

### Personal data this plugin touches

The kinds of real data the plugin handles in use, so the synthetic data covers each kind and never copies a real one.

- The user's Gmail address and the new address, including an own-domain address (GM-06, GM-24; 2026-10-28).
- Full mail messages: headers, bodies, attachments, thread links, and Gmail labels, including Spam, Trash, Sent, Drafts, and user labels (GM-07, GM-25; 2026-10-28).
- Mail that shows an account at a service: sign-up, welcome, receipt, password-reset, and newsletter mail (GM-13, GM-21; 2026-10-28).
- Account details inside that mail: order numbers, partial card numbers, account or member ids, amounts, shipping addresses, and one-time codes (GM-13, GM-14; 2026-10-28).
- Mail in sensitive categories: bank, government, and health senders, whose bodies are the most private in the mailbox (GM-14, GM-15; 2026-10-28).
- Contacts: names, several emails each, phones, postal addresses, birthdays, notes, photos, and groups (GM-08, GM-19; 2026-10-28).
- Calendars: own, shared, and subscribed calendars, with events, attendees, locations, descriptions, recurrence, and reminders (GM-09; 2026-10-28).
- Gmail filters and labels, whose criteria often hold other people's addresses (GM-12; 2026-10-28).
- Credentials: an app password, and any token from the default connect (GM-01, GM-26; 2026-10-28).
- Forwarding settings, and Google's forwarding-confirmation mail with its code (GM-11; 2026-10-28).
- Mail still arriving at Gmail after forwarding starts (GM-21; 2026-10-28).
- The checklist covers services, categories, statuses, order, the services the user added by name, and the user's own guides (GM-14 to GM-18, GM-27, GM-31, GM-32; 2026-10-28).
- Names the user types in to add a service are user input, not mail. They may name a real company the user remembers (GM-32; 2026-10-28).
- The checklist export is a file outside the app that holds the user's own guide text (GM-27; 2026-10-28).
- The notification: the selected recipients, the edited subject and body, and per-recipient send results (GM-19, GM-20, GM-30; 2026-10-28).
- What the optional assistant would be shown: the providers on screen, one sender row, a service name and its seen domains, or the two addresses for a draft (GM-05, GM-28 to GM-30; 2026-10-28).

### Placeholders

The exact stand-ins to use: addresses, names, numbers, ids, secrets, and canary tokens.

- A user's old Gmail address is `<first>.<last>@gmail.test`. It never uses the real `gmail.com` domain, because a person's address must use a reserved domain. (2026-10-28)
- A user's new address is at a reserved provider domain, such as `<first>.<last>@newmail.example.net`. (2026-10-28)
- A power user's own domain is a reserved name, such as `<last>.example.org`, with a second alias on the same domain (GM-24; 2026-10-28).
- Contacts use `<first>.<last>@example.com`, `@example.org`, or `@example.net`. Work contacts use a `.test` company domain, such as `@acme-widgets.test`. (2026-10-28)
- Names come from a fixed invented list that mixes scripts and lengths: ASCII, accented Latin, Cyrillic, CJK, Arabic, a single-word name, and a very long name. (2026-10-28)
- Phone numbers use the fictional ranges: `+1 555 01xx` (NANP 555-0100 to 0199) and the UK drama ranges (`+44 20 7946 0xxx`, `+44 7700 900xxx`). (2026-10-28)
- Postal addresses are invented streets in real cities. They do not use a real house number on a real street. (2026-10-28)
- Card numbers appear only as the last four digits `4242`, or as a well-known test PAN such as `4111 1111 1111 1111`. A full card number never appears in any other form. (2026-10-28)
- Order, member, and account ids follow the shape `TEST-<seeded digits>`. Government ids use the shape `000-00-0000` or a clearly fake `XX000000T`. (2026-10-28)
- One-time codes and the forwarding-confirmation code are `000000` style digits drawn from the seed, always inside mail marked as synthetic. (2026-10-28)
- The app password is the fixed string `fake fake test pass`, which has Google's 16-letter, four-group shape. A second value, `zzzz yyyy xxxx wwww`, is used for the rotate and forget path (GM-26; 2026-10-28).
- Every message body holds a canary token `DLPH-CANARY-BODY-<n>`. Every attachment holds `DLPH-CANARY-ATT-<n>`. Every secret holds or is recorded with `DLPH-CANARY-SECRET-<n>`. A passing run shows that no export, log, backup, or assistant prompt contains a canary it should not (GM-26, GM-27; 2026-10-28).
- Message-IDs use `<seeded-id@gmail.test>` or `<seeded-id@<service-domain>>`. A real Google Message-ID never appears. (2026-10-28)
- Gmail thread and message ids (`X-GM-THRID`, `X-GM-MSGID`) are seeded 64-bit decimals. They do not come from a real mailbox. (2026-10-28)
- Dates fall between 2004-04-01 (Gmail's launch) and today. A small share falls at edges: 1970, before 2004, in the future, and at DST changes. (2026-10-28)
- Text the user writes in their own guide holds a marker `DLPH-OWN-GUIDE-<n>`. A passing export contains it. After Clear, "Use our guide", or Remove, it is gone from the checklist (GM-27, GM-31, GM-32). Tightened on 2026-10-29: own sections use `DLPH-OWN-GUIDE-<n>-S<k>`, and a pasted note uses `DLPH-OWN-GUIDE-<n>-NOTE`. A passing run never shows both for one service (GM-31; 2026-10-28).
- Each seen service address uses a local part that holds `dlph-addr-<n>` on the service's own domain, so a check can show that no address is in the export (GM-27; 2026-10-28).
- Names the user adds come from a fixed list: an invented `.test`-style name and a real brand name; a name in accented Latin, Cyrillic, CJK, and Arabic; a one-character name and a very long name; the empty string, a string of only spaces, and a string of only a tab and no-break spaces; a scanned row's shown name with different case and leading or trailing spaces; and the same name added twice. (GM-32; 2026-10-28)
- Guide text and added names include characters that are special in Markdown and CSV: `|`, `#`, `*`, and a backtick; a comma and a double quote; a line break inside a field; and a leading `=`, `+`, `-`, or `@`. (GM-27; 2026-10-28)

### Generation

- The default seed is `20261028`. Each dataset names its seed and profile. (2026-10-28)
- Every generated dataset ships a ground-truth manifest of expected counts, services, categories, matched kinds, filters, and labels. The manifest comes from the seed, never from the code under test. (2026-10-28)
- No header or body in generated mail reveals its expected category or kind. That ground truth lives only in the manifest. (2026-10-28)
- Every generated message carries a synthetic marker header holding the seed, so a stray file is recognizable as test data. (2026-10-28)
- The Takeout door and the IMAP door generate the same logical mailbox from the same seed, so counts can be compared across doors. (2026-10-28)
- Archive part names follow Takeout's numbered shape, with a timestamp drawn from the seed rather than the clock. File modification times inside the archive come from the seed too. (2026-10-28)
- Personas are fixed: Mara Lindqvist (everyday), Tomás Okafor (power, own domain `okafor.example.org`), Ines Varga (empty), and Dariusz Wren (huge). Their addresses follow the placeholders. (2026-10-28)
- Every person, contact, and calendar time zone comes from a fixed list that includes at least Australia/Sydney, Europe/Berlin, and America/New_York, so the DST edges are known in advance. (2026-10-28)
- Every fake Gmail-side IMAP server rejects and logs every write command, so the read-only promise can be tested. (2026-10-28)
- Assistant tests use a stub that echoes its input. No dataset or state needs a model. (2026-10-28)
- The `huge` profile is opt-in and never runs in the default test run. (2026-10-28)
- Provider tests use invented providers under `.test`, with invented facts. Real provider names appear only in the check of the shipped snapshot's shape, which asserts no fact values. (2026-10-28)
- Address fixtures with an IP literal use only RFC 5737 documentation ranges. (2026-10-28)
- A personal mailbox is an address the manifest marks as a person. `example.com`, `example.org`, and `example.net` never form a service organization. (2026-10-28)
- For these datasets, a service organization is the last two labels of the service domain. Subdomains of that domain are the same row. (2026-10-28)
- A kind matches a whole word in the decoded Subject. The words are sign-up, welcome, verify, receipt, invoice, statement, order, shipping, and subscription. Password and security are one kind. One subject may match two kinds. (2026-10-28)
- A dataset-local catalog of invented `.test` services is the catalog those rows are scored against. A real public domain uses the shipped catalog when it hits, and otherwise the fallback category in the spec. (2026-10-29)
- Kind words match case-insensitively after decoding. `sign-up` is that hyphenated word. `signup`, `sign up`, `preorder`, and `shipped` do not match. (2026-10-29)
- Kinds are shown in this order: sign-up, welcome, verify, password or security, receipt, invoice, statement, order, shipping, subscription, list, wrote. (2026-10-29)
- The sent-mail kind is `wrote`, shown as "I wrote to them", and only the To header counts. A draft does not create a row. (2026-10-29)
- A miss is shown under its organization domain. Seen domains and addresses are the ones in the mail. Unseen catalog domains and addresses stay off the open service. (2026-10-29)
- Clear returns to the shipped sections when one exists, and to the gap when none exists. (2026-10-29)
- Opening a link in tests goes to a stub that records the address. It never opens a real browser or reaches the network (GM-16; 2026-10-29).
- A saved proposal counts as the user's own guide in exports, Clear, "Use our guide", and the update note. (2026-11-01)
- Opening Google's delete page goes to the link stub, which records the address. It never opens a real browser or reaches the network. This widens the GM-16 link-stub rule to GM-23. Accepted 2026-10-30. (GM-16, GM-23; 2026-10-30)
- A source address holds `DLPH-SOURCE-<n>` in its path. Shipped sources use `1` to `19`, and proposal sources start at `101`. Sources point at `.test` pages or a real service's public help pages. (2026-11-02)
- No fake server, link stub, tool stub, or assistant stub receives a `DLPH-SOURCE-` address from a saved guide. A tool stub may return one. (2026-11-02)
- An export check finds each kept source address. It asserts no layout, and it does not assert whether shipped sources are included. (2026-11-02)

### Real names allowed

Which real public names (services, brands, places, providers) may appear, and why.

- Google, Gmail, Google Takeout, Google Calendar, and Google Contacts may be named, because the stories name them and the user sees them. (2026-10-28)
- The real Google sender domains for system mail (`accounts.google.com`, `google.com`, and the forwarding-confirmation sender) may appear in service mail only. They are not used as a person's address. (2026-10-28)
- The providers in the landscape snapshot may be named, such as Proton Mail, Tuta, Fastmail, mailbox.org, and Posteo, because GM-03 lists them and GM-06 guides signup at each one. (GM-03, GM-06; 2026-10-28)
- Well-known services may use their real public sender domains, so sender grouping is tested: for example `netflix.com`, `amazon.com`, `github.com`, `paypal.com`, `spotify.com`, `linkedin.com`, `facebookmail.com`, and `substack.com`. (2026-10-28)
- Each category in GM-14 has at least one real well-known service and at least one invented `.test` service, such as `first-harbor-bank.test`, `city-permits.gov.test`, and `greenleaf-clinic.test`. (GM-14; 2026-10-28)
- Real banks, government agencies, and health providers may be named only through their public brand and sender domain. Message bodies hold no real account details or real case wording. (2026-10-28)
- Bulk-mail platforms may appear in list and bounce headers, such as `mailchimp.com` or `sendgrid.net`, so a service behind a sending platform is tested. (2026-10-28)
- Real cities and countries may appear in addresses, event locations, and time zones. (2026-10-28)
- No real person may be named, including public figures, Google staff, or provider founders. (2026-10-28)
- A name the user adds may be a real public brand, because a user adds companies they remember. It carries no domains, addresses, or account details (GM-32; 2026-10-28).

### Never

What must not appear in any test data for this plugin.

- No real mailbox, Takeout archive, contacts file, or calendar, in whole or in part. That includes a real one that has been "anonymized". (2026-10-28)
- No values from Ken's shape check. Only paths, header names, and counts may shape the generator. (2026-10-28)
- No real `@gmail.com` address, and no address at a real provider domain, for any person. (2026-10-28)
- No real one-time code, app password, OAuth token, cookie, or forwarding-confirmation code. (2026-10-28)
- No full card number, real bank account number, real government id, or real medical detail, even if invented to look real. (2026-10-28)
- No message, contact, or event text copied from a real service's mail. Write short invented wording that has the same structure. (2026-10-28)
- No real unsubscribe URL, or other link, that would act on a real account if opened. Links to real services point only at their public home or help pages. (2026-10-28)
- No test data that sends mail to a real address, or forwards to one. Fake SMTP and IMAP servers only. (2026-10-28)
- No secret or canary in a checklist export, backup, log, or assistant prompt fixture that is meant to pass. (2026-10-28)
- No seen domain list or service address in an export fixture that is meant to pass (GM-27; 2026-10-28).
- No link on a section of the user's own guide that would act on a real account. Links point at `.test` pages or at a real service's public help pages (GM-27, GM-31; 2026-10-28).
- No dataset that needs a model, an AI account, or a network connection to be generated. (2026-10-28)
- Opening a `mailto:` address in tests goes to the link stub, which records it. No mail app opens and no mail is sent (GM-16; 2026-11-07).
- Nothing is ever posted to a List-Unsubscribe address. RFC 8058 one-click is never acted on in tests (GM-16; 2026-11-07).
- A journey state that crosses blocks takes its archive and every count from one dataset's manifest, never mixing D01 and D17 (GM-07, GM-16; 2026-11-09).

### Claude stub

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-01 | Stand-ins | One local Claude stub plays the Messages API with the web search and web fetch server tools. Its searches, fetched pages, replies, token usage, and errors are fixed text from the manifest. It records every request and reaches no network | GM-29, GM-37 | 2026-11-13 |
| R-02 | Stand-ins | The Claude key is the fixed string `fake-claude-key-DLPH-CANARY-SECRET-301`, and the wrong key is `fake-claude-key-DLPH-CANARY-SECRET-302`. Neither has a real key's shape, so secret scanners stay quiet | GM-29, GM-37 | 2026-11-13 |
| R-03 | Stand-ins | Never use a real Claude key or the real Claude API, and no test spends money | GM-29, GM-37 | 2026-11-13 |
| R-04 | Never sent or stored | The Claude stub, like the assistant and tool stubs, receives no canary, mail address, `dlph-addr-` address, `DLPH-OWN-GUIDE-` marker, flag reason, or List-Unsubscribe value. The only exception is the key, which may appear in its auth header only | GM-16, GM-29, GM-37, GM-39 | 2026-11-13 |

## Sources

- [RFC 4155](https://www.rfc-editor.org/rfc/rfc4155): the mbox format.
- [RFC 5322](https://www.rfc-editor.org/rfc/rfc5322): message headers.
- [RFC 2045](https://www.rfc-editor.org/rfc/rfc2045) to 2049: MIME.
- [RFC 2047](https://www.rfc-editor.org/rfc/rfc2047): encoded words in headers.
- [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986), sections 3.1 and 3.2: the scheme, host, userinfo, and port of a URI.
- [RFC 2369](https://www.rfc-editor.org/rfc/rfc2369) and [RFC 2919](https://www.rfc-editor.org/rfc/rfc2919): list headers.
- [RFC 8058](https://www.rfc-editor.org/rfc/rfc8058): one-click unsubscribe.
- [RFC 2426](https://www.rfc-editor.org/rfc/rfc2426) and [RFC 6350](https://www.rfc-editor.org/rfc/rfc6350): vCard 3.0 and 4.0.
- [RFC 5545](https://www.rfc-editor.org/rfc/rfc5545): iCalendar.
- [RFC 9051](https://www.rfc-editor.org/rfc/rfc9051), with RFC 3501 as the floor, and [RFC 6154](https://www.rfc-editor.org/rfc/rfc6154): IMAP4rev2 and special-use folders.
- [RFC 6409](https://www.rfc-editor.org/rfc/rfc6409) and [RFC 5321](https://www.rfc-editor.org/rfc/rfc5321): mail submission and SMTP.
- [RFC 6352](https://www.rfc-editor.org/rfc/rfc6352) and [RFC 4791](https://www.rfc-editor.org/rfc/rfc4791): CardDAV and CalDAV.
- [RFC 2606](https://www.rfc-editor.org/rfc/rfc2606) and [RFC 6761](https://www.rfc-editor.org/rfc/rfc6761): reserved names, including `.invalid` and `localhost`.
- [RFC 5321 §4.5.3.1](https://www.rfc-editor.org/rfc/rfc5321#section-4.5.3.1): size limits for the local part, the domain, and the path.
- [RFC 3696 §3](https://www.rfc-editor.org/rfc/rfc3696#section-3): notes on checking an address.
- [RFC 6531](https://www.rfc-editor.org/rfc/rfc6531): non-ASCII local parts.
- [RFC 5891](https://www.rfc-editor.org/rfc/rfc5891) and RFC 3492: IDNA2008 and Punycode.
- [RFC 5737](https://www.rfc-editor.org/rfc/rfc5737): documentation address ranges.
- [Unicode TS #39](https://www.unicode.org/reports/tr39/): confusable characters.
- ISO 4217 currency codes, and IEC 80000-13 binary prefixes.
- Google, [Download your Google data](https://support.google.com/accounts/answer/3024190) (Takeout).
- Google, [Gmail IMAP extensions](https://developers.google.com/gmail/imap/imap-extensions).
- Google, [Sign in with app passwords](https://support.google.com/accounts/answer/185833).
- Google, [Automatically forward Gmail messages](https://support.google.com/mail/answer/10957).
- NANP fictional numbers 555-0100 to 0199, and [Ofcom drama numbers](https://www.ofcom.org.uk/phones-and-broadband/phone-numbers/numbers-for-drama).

- Anthropic, [Web search tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-search-tool) and [Web fetch tool](https://platform.claude.com/docs/en/agents-and-tools/tool-use/web-fetch-tool): the server tools the Claude stub plays.
- Anthropic, [API errors](https://platform.claude.com/docs/en/api/errors): the error shapes the Claude stub returns.
- The tool versions and the exact result fields should be confirmed against those pages. Data asserts no field names.

Several things are not fully documented in public. These are left to Ken's shape check: Takeout file and folder names, the split-part naming, the mbox `From ` line shape, the quoting in `X-Gmail-Labels`, and where filters live.

## Personas

All names are invented. Every address uses a reserved domain, following the placeholders in [the rules](core.md).

| Persona | Role | Old address | New address | Settings |
| --- | --- | --- | --- | --- |
| Mara Lindqvist | Everyday user, main persona. About 15 years of mail, one Takeout archive. Lives in Australia/Sydney. | `mara.lindqvist@gmail.test` | `mara.lindqvist@newmail.example.net` | AI off |
| Tomás Okafor | Power user. Owns a domain, uses IMAP with an app password, exports the checklist. Lives in Europe/Berlin. | `tomas.okafor@gmail.test` | `tomas@okafor.example.org`, alias `mail@okafor.example.org` | AI off. The D16 states have AI on, and the D22 states and `gmail-guide-assistant-claude` also have Claude as the model, through the Claude stub. |
| Ines Varga | Nearly empty account: a few messages, no contacts, no calendar. | `ines.varga@gmail.test` | `ines.varga@newmail.example.net` | AI off |
| Dariusz Wren | Very large account, used for stress runs only. Lives in America/New_York. | `dariusz.wren@gmail.test` | `dariusz.wren@newmail.example.net` | AI off |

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

## Edge-case fixtures

Fixtures are small and hand-written. Each one uses the placeholder rules.

## Journey states

Every state starts from an empty data folder. Unless a row says otherwise, the user is Mara, AI is off, and no model is downloaded.

| State | What is already done |
| --- | --- |
| `gmail-prepare-started` | The journey has started and was left on the Prepare part. The Takeout instructions and the load step are shown. No archive is loaded yet, and there is no checklist and no copied mail. Prepare is assumed to cover Assess through Set up (see Gaps). |
| `gmail-assessed` | D01 `small` is loaded and the summary is shown. The user has not yet chosen to continue. |
| `gmail-finished-dormant` | The backup is marked done, dormant is chosen, and the journey is finished. Watching is still on. The provider and mailbox are those of `gmail-monitor-proposals`. One variant is at Proton, which the app cannot read. |
| `gmail-finished-deleted` | The backup is skipped with confirmation. Delete is confirmed and the user continues to Google's delete page (link stub). The journey is finished. Watching is still on. The provider and mailbox are those of `gmail-monitor-proposals`. |
| `gmail-scan-complete` | All 20 D17 rows. AI off. Explanation visible. Mailbox unchanged. |
| `gmail-overview-import-waiting` | D01 `small`, read and scanned, so Move and Accounts take their counts from one dataset. Prepare is done with a provider the app cannot write to and the new address. Move waits: mail is saved as a file and not yet marked imported, and contacts and calendar are not started. Accounts is in progress: 6 handled (3 done, 1 skipped, 1 unsubscribe, 1 delete account instead). Finish not started (GM-07, GM-13, GM-16; 2026-11-09). |
| `gmail-overview-folder-failed` | `gmail-move-folder-failed` (D01 `small` against D08), then scanned. Prepare is done with a provider behind the fake IMAP server. Move: every folder copied except one user-label folder, failed when the fake server drops halfway; contacts and calendar copied; no check yet. Forwarding is added, with Google's confirmation mail and its seeded code at the new address, not yet confirmed. Accounts is in progress: 3 handled (2 done, 1 unsubscribe). Gmail is unchanged, and the fake Gmail side logged no writes (GM-07, GM-11, GM-16; 2026-11-09). |

## Proposed rules

From the 2026-11-05 refresh, waiting for Ken to accept or drop each one.
