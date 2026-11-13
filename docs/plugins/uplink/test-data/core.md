# Uplink test data: core

The rules every flow area shares. Drawn fresh on 2026-11-13 in chunk 38b; R-01 to R-18 are retired. The spec sections below the rules are redrawn in 38c to 38e.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-19 | Never sent or stored | Every person, the user too, has an invented name and an address on example.com, example.org, example.net, or a `.test` or `.invalid` name | GM-01, GM-08, GM-19, GM-20, GM-24 | 2026-11-13 |
| R-20 | Never sent or stored | No real archive, mailbox, password, key, or person enters the generator or its data; a real Takeout is opened only by the maintainer, outside it | GM-01, GM-26, GM-41 | 2026-11-13 |
| R-21 | Never sent or stored | Each archive plants one canary per kind (body, subject, address, unsubscribe link, contact name, app password, Claude key, flag reason, own guide), and each dataset lists where its canaries may show | GM-13, GM-16, GM-26, GM-31, GM-37, GM-39 | 2026-11-13 |
| R-22 | Never sent or stored | A request to Claude or a search tool holds only service names, domains, and task names, plus a check's current sections and why; no canary of R-21 | GM-29, GM-37, GM-39 | 2026-11-13 |
| R-23 | Never sent or stored | An export holds no body, subject, address, unsubscribe-link, or app-password canary, and no address list | GM-26, GM-27, GM-38 | 2026-11-13 |
| R-24 | Never sent or stored | The hand-over to Downlink holds only the names and domains of the services ticked | GM-33 | 2026-11-13 |
| R-25 | Never sent or stored | The app-password and Claude-key canaries appear in no log, export, plain-text backup, error shown, or screen after save | GM-26, GM-37 | 2026-11-13 |
| R-26 | Never sent or stored | Own-guide, edited-found-guide, and flag-reason canaries reach no outgoing request | GM-31, GM-38, GM-39 | 2026-11-13 |
| R-27 | State | Every dataset runs with AI off and no model downloaded; AI stories get only the data the assistant would be shown | GM-05, GM-28, GM-29, GM-30, GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41 | 2026-11-13 |
| R-28 | Never sent or stored | Phone numbers come from fictional ranges only (NANP 555-0100 to 555-0199, Ofcom drama ranges); postal addresses and order or account numbers are invented | GM-08, GM-13 | 2026-11-13 |
| R-29 | Data markers | Every planted message, contact, event, service, and canary carries a `DLPH-` marker from its dataset's declared range, and ranges never overlap | GM-01, GM-13, GM-21 | 2026-11-13 |
| R-30 | Stand-ins | The app password and the Claude key are fakes not in a real secret's shape, so secret scanners stay quiet; neither is ever checked against a real service | GM-26, GM-37 | 2026-11-13 |
| R-31 | Stand-ins | No run reaches the network: Gmail IMAP, the new provider, sending, Claude, search, and web pages are local stand-ins on loopback | GM-07, GM-20, GM-21, GM-26, GM-29, GM-37 | 2026-11-13 |
| R-32 | Stand-ins | Each stand-in logs every request it gets, so a run can show what was sent, and that nothing was | GM-13, GM-17, GM-26, GM-37 | 2026-11-13 |
| R-33 | Stand-ins | The Gmail-side stand-in refuses and logs any command that would change mail, labels, or settings | GM-01, GM-07, GM-09, GM-13, GM-26 | 2026-11-13 |
| R-34 | Trust | Services may use their real public domain, such as netflix.com, for grouping and catalog hits; each dataset mixes them with invented `.test` services for the unknown path | GM-13, GM-14, GM-16, GM-32 | 2026-11-13 |
| R-35 | Trust | A link planted in mail or a stand-in page, even for a real-domain service, points at `.invalid` or a stand-in host, so nothing a test opens reaches a real site; a stub reply may name a real-domain https address that no test opens (accepted 2026-11-13, 38c) | GM-16, GM-29, GM-37 | 2026-11-13 |
| R-36 | Trust | Real non-service names are only those the stories give (Google, Gmail, `imap.gmail.com`, the landscape providers, Claude), and each connection to them goes to a stand-in | GM-03, GM-26, GM-37 | 2026-11-13 |
| R-37 | Time | Every dataset names a fixed today; neither the generator nor the app under test reads the clock for it | GM-02, GM-13, GM-16, GM-38, GM-39 | 2026-11-13 |
| R-38 | State | A dataset comes from a fixed default seed; the same seed and size profile give the same bytes | GM-01, GM-13 | 2026-11-13 |
| R-39 | State | Each dataset starts in its own empty app home, and nothing carries over between datasets | GM-01, GM-17, GM-32 | 2026-11-13 |
| R-41 | Shipping | Unit and tool runs use a fixture catalog (R-89); no run writes the shipped catalog, and GM-41 writes only to a scratch copy of the repository | GM-14, GM-16, GM-41 | 2026-11-13 |
| R-42 | Shipping | A shipped-catalog check finds no `DLPH-` marker, no canary, and no reserved or `.test` domain | GM-41 | 2026-11-13 |
| R-89 | Shipping | App screen and end-to-end runs read the shipped catalog without writing to it; fixture catalog v1 and v2 serve unit and tool runs only | GM-16, GM-29, GM-31, GM-32, GM-34 | 2026-11-13 |
| R-90 | Shipping | A state that needs a shipped guide names the real-domain service and what its guide must have; the build fails, not the screen, when the shipped catalog lacks it | GM-16, GM-31 | 2026-11-13 |
| R-91 | Stand-ins | In app runs, every link the user opens, a shipped guide's real https link too, goes to the link stand-in, which logs it and opens nothing | GM-16, GM-31 | 2026-11-13 |
| R-94 | State | Each archive and part is hashed, with its modified time, before the pick and after every Assess and scan step; all must match | GM-01, GM-02, GM-13 | 2026-11-13 |
| R-100 | Stand-ins | Assess and the scan over IMAP use read-only selects and header fetches only; the stand-in log shows no body section and no STORE, COPY, MOVE, EXPUNGE, APPEND, CREATE, DELETE, or RENAME | GM-13, GM-26 | 2026-11-13 |
| R-101 | Data markers | D27, D28, and D29 use `DLPH-D27-`, `DLPH-D28-`, and `DLPH-D29-`; D23 mail inside them keeps `DLPH-D23-` | GM-01, GM-13, GM-26 | 2026-11-13 |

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
| Tomás Okafor | Power user. Owns a domain, uses IMAP with an app password, exports the checklist. Lives in Europe/Berlin. | `tomas.okafor@gmail.test` | `tomas@okafor.example.org`, alias `mail@okafor.example.org` | AI off. The D24 `gmail-ask-` states have AI on, and the D25 `gmail-gtab-` states and the D24 Claude states have Claude as the model, through the Claude stub. |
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

## Old proposed rules

From the 2026-11-05 refresh, waiting for Ken to accept or drop each one.
