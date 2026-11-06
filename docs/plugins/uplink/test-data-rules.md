# Uplink test-data rules

Rules the test-data designer follows for this plugin, on top of the generic rules. Drafted blind from the overview and stories on 2026-10-28. Process: [test-data-process.md](../../workflow/test-data-process.md).

Status: reviewed by Ken on 2026-10-28.

## Personal data this plugin touches

The kinds of real data the plugin handles in use, so the synthetic data covers each kind and never copies a real one.

- The user's Gmail address and the new address, including an own-domain address (GM-06, GM-24).
- Full mail messages: headers, bodies, attachments, thread links, and Gmail labels, including Spam, Trash, Sent, Drafts, and user labels (GM-07, GM-25).
- Mail that shows an account at a service: sign-up, welcome, receipt, password-reset, and newsletter mail (GM-13, GM-21).
- Account details inside that mail: order numbers, partial card numbers, account or member ids, amounts, shipping addresses, and one-time codes (GM-13, GM-14).
- Mail in sensitive categories: bank, government, and health senders, whose bodies are the most private in the mailbox (GM-14, GM-15).
- Contacts: names, several emails each, phones, postal addresses, birthdays, notes, photos, and groups (GM-08, GM-19).
- Calendars: own, shared, and subscribed calendars, with events, attendees, locations, descriptions, recurrence, and reminders (GM-09).
- Gmail filters and labels, whose criteria often hold other people's addresses (GM-12).
- Credentials: an app password, and any token from the default connect (GM-01, GM-26).
- Forwarding settings, and Google's forwarding-confirmation mail with its code (GM-11).
- Mail still arriving at Gmail after forwarding starts (GM-21).
- The checklist covers services, categories, statuses, order, the services the user added by name, and the user's own guides (GM-14 to GM-18, GM-27, GM-31, GM-32).
- Names the user types in to add a service are user input, not mail. They may name a real company the user remembers (GM-32).
- The checklist export is a file outside the app that holds the user's own guide text (GM-27).
- The notification: the selected recipients, the edited subject and body, and per-recipient send results (GM-19, GM-20, GM-30).
- What the optional assistant would be shown: the providers on screen, one sender row, a service name and its seen domains, or the two addresses for a draft (GM-05, GM-28 to GM-30).

## Placeholders

The exact stand-ins to use: addresses, names, numbers, ids, secrets, and canary tokens.

- A user's old Gmail address is `<first>.<last>@gmail.test`. It never uses the real `gmail.com` domain, because a person's address must use a reserved domain.
- A user's new address is at a reserved provider domain, such as `<first>.<last>@newmail.example.net`.
- A power user's own domain is a reserved name, such as `<last>.example.org`, with a second alias on the same domain (GM-24).
- Contacts use `<first>.<last>@example.com`, `@example.org`, or `@example.net`. Work contacts use a `.test` company domain, such as `@acme-widgets.test`.
- Names come from a fixed invented list that mixes scripts and lengths: ASCII, accented Latin, Cyrillic, CJK, Arabic, a single-word name, and a very long name.
- Phone numbers use the fictional ranges: `+1 555 01xx` (NANP 555-0100 to 0199) and the UK drama ranges (`+44 20 7946 0xxx`, `+44 7700 900xxx`).
- Postal addresses are invented streets in real cities. They do not use a real house number on a real street.
- Card numbers appear only as the last four digits `4242`, or as a well-known test PAN such as `4111 1111 1111 1111`. A full card number never appears in any other form.
- Order, member, and account ids follow the shape `TEST-<seeded digits>`. Government ids use the shape `000-00-0000` or a clearly fake `XX000000T`.
- One-time codes and the forwarding-confirmation code are `000000` style digits drawn from the seed, always inside mail marked as synthetic.
- The app password is the fixed string `fake fake test pass`, which has Google's 16-letter, four-group shape. A second value, `zzzz yyyy xxxx wwww`, is used for the rotate and forget path (GM-26).
- Any connect token is the literal `TEST-TOKEN-<seed>-<n>`.
- Every message body holds a canary token `DLPH-CANARY-BODY-<n>`. Every attachment holds `DLPH-CANARY-ATT-<n>`. Every secret holds or is recorded with `DLPH-CANARY-SECRET-<n>`. A passing run shows that no export, log, backup, or assistant prompt contains a canary it should not (GM-26, GM-27).
- Message-IDs use `<seeded-id@gmail.test>` or `<seeded-id@<service-domain>>`. A real Google Message-ID never appears.
- Gmail thread and message ids (`X-GM-THRID`, `X-GM-MSGID`) are seeded 64-bit decimals. They do not come from a real mailbox.
- Dates fall between 2004-04-01 (Gmail's launch) and today. A small share falls at edges: 1970, before 2004, in the future, and at DST changes.
- Text the user writes in their own guide holds a marker `DLPH-OWN-GUIDE-<n>`. A passing export contains it. After Clear, "Use our guide", or Remove, it is gone from the checklist (GM-27, GM-31, GM-32). Tightened on 2026-10-29: own sections use `DLPH-OWN-GUIDE-<n>-S<k>`, and a pasted note uses `DLPH-OWN-GUIDE-<n>-NOTE`. A passing run never shows both for one service (GM-31).
- Each seen service address uses a local part that holds `dlph-addr-<n>` on the service's own domain, so a check can show that no address is in the export (GM-27).
- Names the user adds come from a fixed list (GM-32): an invented `.test`-style name and a real brand name; a name in accented Latin, Cyrillic, CJK, and Arabic; a one-character name and a very long name; the empty string, a string of only spaces, and a string of only a tab and no-break spaces; a scanned row's shown name with different case and leading or trailing spaces; and the same name added twice.
- Guide text and added names include characters that are special in Markdown and CSV (GM-27): `|`, `#`, `*`, and a backtick; a comma and a double quote; a line break inside a field; and a leading `=`, `+`, `-`, or `@`.

## Generation

Accepted from the spec's proposed rules on 2026-10-28.

- The default seed is `20261028`. Each dataset names its seed and profile.
- Every generated dataset ships a ground-truth manifest of expected counts, services, categories, matched kinds, filters, and labels. The manifest comes from the seed, never from the code under test.
- No header or body in generated mail reveals its expected category or kind. That ground truth lives only in the manifest.
- Every generated message carries a synthetic marker header holding the seed, so a stray file is recognizable as test data.
- The Takeout door and the IMAP door generate the same logical mailbox from the same seed, so counts can be compared across doors.
- Archive part names follow Takeout's numbered shape, with a timestamp drawn from the seed rather than the clock. File modification times inside the archive come from the seed too.
- Localized Takeout folder names use placeholders until Ken's shape check confirms the real ones. No localized name is guessed and then trusted.
- Personas are fixed: Mara Lindqvist (everyday), Tomás Okafor (power, own domain `okafor.example.org`), Ines Varga (empty), and Dariusz Wren (huge). Their addresses follow the placeholders.
- Every person, contact, and calendar time zone comes from a fixed list that includes at least Australia/Sydney, Europe/Berlin, and America/New_York, so the DST edges are known in advance.
- Every fake Gmail-side IMAP server rejects and logs every write command, so the read-only promise can be tested.
- Straggler mail is addressed to the old `gmail.test` address and delivered to the fake new mailbox with forwarding headers. It never touches a real mailbox.
- Assistant tests use a stub that echoes its input. No dataset or state needs a model.
- The `huge` profile is opt-in and never runs in the default test run.
- Forwarding-confirmation mail may use Google's real sender domain, with a seeded code, in English plus one other language.

Accepted from the spec's proposed rules on 2026-10-28, after GM-03 to GM-05 and GM-24 were revised.

- Provider tests use invented providers under `.test`, with invented facts. Real provider names appear only in the check of the shipped snapshot's shape, which asserts no fact values.
- A synthetic provider snapshot names its seed and its date, and does not depend on the clock.
- The provider-step assistant prompt holds only the on-screen rows, the snapshot date, and the question.
- Besides the echo stub, assistant tests may use scripted stub replies that try to pick, reorder, or add a provider. They are fixed strings, not model output.
- Address fixtures with an IP literal use only RFC 5737 documentation ranges.
- Address checks run with the network blocked, or against a fake resolver, never against real DNS.

Accepted from the spec's proposed rules on 2026-10-28, after GM-13, GM-27, GM-28, and GM-32 were accepted.

- A personal mailbox is an address the manifest marks as a person. `example.com`, `example.org`, and `example.net` never form a service organization.
- For these datasets, a service organization is the last two labels of the service domain. Subdomains of that domain are the same row.
- A kind matches a whole word in the decoded Subject. The words are sign-up, welcome, verify, receipt, invoice, statement, order, shipping, and subscription. Password and security are one kind. One subject may match two kinds.
- List-Id and the RFC 2369 list headers create a list match. List-Unsubscribe-Post does so only together with List-Unsubscribe.
- When `mailchimp.com`, `sendgrid.net`, or `substack.com` appears as Return-Path, Sender, From, or the List-Id namespace, and the From domain, the Reply-To domain, or the List-Id phrase names another organization, the row is that organization.
- The message count is every message attributed to the organization, including messages with no kind of their own.
- A message with no Date still counts, and it does not set the earliest or latest date.
- The GM-28 prompt holds only the visible row: organization, category, status, message count, first and last year as the row shows them, and kinds found. Tightened 2026-11-06 (GM-13).
- GM-28 assistant tests may use a scripted stub reply that names a different category. The reply is the fixed string "This should be Newsletters."

Accepted from the spec's proposed rules on 2026-10-29, after the categorization and guide wording was accepted.

- A dataset-local catalog of invented `.test` services is the catalog those rows are scored against. A real public domain uses the shipped catalog when it hits, and otherwise the fallback category in the spec.
- A Gmail category label does not by itself create a row, add a kind, or set a category.
- Kind words match case-insensitively after decoding. `sign-up` is that hyphenated word. `signup`, `sign up`, `preorder`, and `shipped` do not match.
- Kinds are shown in this order: sign-up, welcome, verify, password or security, receipt, invoice, statement, order, shipping, subscription, list, wrote.
- The sent-mail kind is `wrote`, shown as "I wrote to them", and only the To header counts. A draft does not create a row.
- A miss is shown under its organization domain. Seen domains and addresses are the ones in the mail. Unseen catalog domains and addresses stay off the open service.
- The GM-29 prompt on Find and Check is the shown name and the seen domains. A question the user types is ordinary chat and holds the question. Its proposal is stored only when the user saves it, as their sections.
- Clear returns to the shipped sections when one exists, and to the gap when none exists.

Accepted from the rules refresh on 2026-10-29, after GM-18, GM-27, and GM-32 changed.

- The user actions in a journey state are a fixed script listed with that state, in order (GM-18, GM-27, GM-32). They cover status marks, moves, reorders, added names, own guides, the filter applied, and collapsed groups. The expected checklist after the script goes in the manifest.
- A seeded checklist state has at least one service in each of the five statuses. It has one category with exactly one service, and at least one category with none (GM-18).
- The manifest records the expected order of the list for each filter the state uses, so Next and its wrap from last back to first can be checked (GM-18).
- Each checklist state includes a filter that matches exactly one service and a filter that matches none (GM-18).
- The manifest counts services added by name in the progress totals like any other service, by status (GM-18, GM-32). Ken confirmed this on 2026-10-29.
- A category with no services is not shown as a group (GM-18). The accepted frames show no empty group.
- Leading and trailing whitespace of any kind, including a tab and a no-break space, is trimmed from an added name. A name of only whitespace adds nothing (GM-32). Ken decided this on 2026-10-29.
- The export state includes all of these at once (GM-27): a filter and a collapsed group, both active when the user exports; a service with a shipped guide and no own guide; a service with a shipped guide and own sections; a service with no shipped guide and an own pasted note; and an added service with a status other than to do.
- An added service has no domains, no addresses, and no messages in the manifest. It is Unsorted and to do, even when its name matches a catalog service (GM-32).
- The Remove fixture is an added service with a status other than to do and its own guide. After Remove, neither its marker nor its row remains (GM-32).

Accepted from the rules refresh on 2026-10-29, after APP-24, GM-16, GM-27, and GM-31 changed for the service guide.

- A shipped guide in a dataset-local catalog has at least three sections. At least one holds a paragraph and at least one holds steps. At least one has no link buttons, and at least one has two or more (GM-16, APP-24).
- Shipped guide text holds the marker `DLPH-OUR-GUIDE-<version>-<n>`, so a check can tell which guide version is on screen (GM-16, GM-31).
- A link button's label holds `DLPH-LINK-<n>`. Its address is `https://help.<service>.test/<path>` or a real service's public help page. Labels include non-ASCII text, a very long label, and a label with Markdown and CSV special characters (GM-16, GM-31).
- Some link addresses hold a comma, `|`, `(`, `)`, `#`, and a percent-encoded space, so the Markdown and CSV exports are tested for links (GM-27).
- Opening a link in tests goes to a stub that records the address. It never opens a real browser or reaches the network (GM-16).
- Plugin-update tests use two seeded shipped-guide snapshots, v1 and v2, for the same invented `.test` services. Each snapshot names its seed and its date and does not depend on the clock (GM-16, GM-31, APP-05).
- From v1 to v2, the update state includes a service whose guide changes and that has an own guide, a service whose guide changes and that has none, and a service whose guide is unchanged and that has an own guide. The manifest marks where the update note is expected (GM-16, GM-31).
- The update-note script runs, in order: View, Back to yours, leave the service and return, pause and restart, then Use our guide or edit mine. The manifest records whether the note is present after each action. Status is unchanged throughout (GM-31).
- The section-collapse script collapses a section, leaves the service, and returns. The manifest expects every section open again (GM-16).
- An export check finds each own-guide marker, link label, and link address. It does not assert how sections, steps, or links are laid out, or whether shipped guide text is included (GM-27).
- The export state adds a service with own sections that hold steps and link buttons, and a service with an update note pending when the user exports (GM-27).
- Fixtures may include a section with an empty heading, a section with empty text, a link with a non-https address, and a service that gains a shipped guide only in v2. Data asserts nothing about these until a story decides them (GM-16, GM-31).

Accepted from the spec's proposed rules on 2026-10-29, after the guide refresh.

- A guide that is unchanged from v1 to v2 keeps its `-v1-` markers in v2, so the marker's version names the text and not the snapshot.
- An enumerated dataset does not assert the shipped-guide column for a real domain, because only the dataset-local catalog is known.
- Fixtures that the rules say assert nothing are separate catalog variants. They are never part of the v1 or v2 that D19 and D20 use.
- Shipped link labels use `DLPH-LINK-1` to `19`, and own-guide labels start at `21`, so a check can tell them apart. Own-guide markers in D20 start at `11`, apart from D19's.
- A passing run shows that no fake SMTP or IMAP server, link stub, or assistant stub receives a `DLPH-OWN-GUIDE-` marker (GM-31).

Accepted from the spec's proposed rules on 2026-10-29, after the GM-06 and GM-24 refresh.

- Each provider in a synthetic snapshot has a setup guide whose text holds `DLPH-SETUP-GUIDE-<n>`, so a check can tell which provider's guide is on screen (GM-06).
- Setup-step checks find the three things the plugin cannot do, the action on the provider's site, and when to come back. They do not assert the wording (GM-06).
- An own-domain address is accepted, and the own-domain note shows with its Advanced tag, in every state. No dataset or state sets an advanced mode (GM-24). Tightened 2026-11-06 (E2E-048).

Accepted from the spec's proposed rules on 2026-11-01, after the GM-29 refresh.

- Besides the echo stub, GM-29 assistant tests may use scripted stub replies. They are fixed strings, not model output.
- Proposal text holds `DLPH-PROPOSAL-<n>-S<k>`, so a check can tell an unsaved or saved proposal from text the user typed.
- Proposal link labels and D16 own-guide markers start at `101`, apart from D19 and D20.
- The GM-29 tool stub is one local server stub offering Search the web and Read a web page. Both are fixed text, record what they receive, reach no network, and need no account.
- A scripted chat reply in a GM-29 test holds `DLPH-CHAT-<n>`, so a check can tell it from proposal text.
- A proposal link is on a site from the mail when its registrable domain, compared case-insensitively, is that of a seen domain. Anything else is marked.
- Only the host decides the mark. The label, userinfo, path, and query do not count.
- A link's scheme is compared case-insensitively, per RFC 3986 section 3.1, so `HTTPS://` counts as https and Save keeps it.
- When Save leaves out a link, the text of its section stays.
- The tool stub, like the assistant stub, receives no `DLPH-OWN-GUIDE-` marker, canary, or mail address. The read stub receives web addresses from the search results.
- A saved proposal counts as the user's own guide in exports, Clear, "Use our guide", and the update note.

Accepted from the spec's proposed rules on 2026-10-30, after the GM-20 refresh.

- Whether the plugin can send from a provider is a per-provider flag in the dataset manifest. Tests never infer it from a real provider's name (GM-20).
- The no-send path runs with no fake SMTP server listening. Any connection attempt fails the run (GM-20).
- A "told" record holds only recipient addresses and when the user marked them. It holds no body canary and no message text (GM-20).
- The path where the new mailbox cannot be read uses a fake new mailbox that refuses login, and a variant with no listener. Neither reaches the network (GM-21). Accepted 2026-10-30.
- A newer Takeout for Monitor uses the same seed's mailbox with a later seeded archive timestamp, plus the straggler mix as mail received at Gmail (GM-21). Accepted 2026-10-30.
- Reading a newer Takeout causes no write to the fake new mailbox, and leaves the Prepare archive's manifest counts and the move results unchanged (GM-21). Accepted 2026-10-30.
- Checks that watching goes on deliver straggler mail after a finished journey state. After Stop, a delivered message proposes nothing (GM-21). Accepted 2026-10-30.
- "Still to do" counts only the To do status, including services added by name (GM-23). Accepted 2026-10-30.
- Opening Google's delete page goes to the link stub, which records the address. It never opens a real browser or reaches the network. This widens the GM-16 link-stub rule to GM-23. Accepted 2026-10-30.
- The `retire-none-to-do` fixture is exempt from the rule that a seeded checklist state has every status (GM-23). Accepted 2026-10-30.

Accepted from the spec's proposed rules on 2026-11-02, after the guide sources refresh.

- A source address holds `DLPH-SOURCE-<n>` in its path. Shipped sources use `1` to `19`, and proposal sources start at `101`. Sources point at `.test` pages or a real service's public help pages.
- A shipped guide in a dataset-local catalog has at least one source and one checked date. The date comes from the snapshot, not the clock, and differs by guide and version, so a check can tell them apart. A guide unchanged from v1 to v2 keeps its date.
- A paragraphs-only guide with no source is a separate catalog variant, exempt from the rule that a shipped guide holds steps. It is never part of the v1 or v2 that D19 and D20 use.
- A check of the shipped catalog finds a source with an address and a date on every guide with steps. It asserts no fact values.
- The search stub's results are a fixed list of addresses, and the manifest records it. A source counts as returned when it was one of those and its page was read.
- The search check takes out the shown name and compares what remains across rows with the same request. It asserts no wording.
- The rule against seen domains in the search does not apply to a shown name, because a miss is shown under its organization domain.
- "Up to 3" means at most 3 different addresses in one request, and a failed read counts as one.
- A search result's scheme is compared case-insensitively, as for a link, so `HTTPS://` is read.
- A tool allowed only for another plugin counts as not allowed for this one.
- A Check run against saved sources uses search results `DLPH-SOURCE-131` and `-132`, apart from the saved `-101` and `-102`.
- The rules for a link in a proposal apply to a source: the whole address shows, nothing opens from the panel, and only the host decides the mark. A source that is not https is not shown.
- No fake server, link stub, tool stub, or assistant stub receives a `DLPH-SOURCE-` address from a saved guide. A tool stub may return one.
- An export check finds each kept source address. It asserts no layout, and it does not assert whether shipped sources are included.
- An export check that the file says nothing about an update compares it with an export made before the update, ignoring shipped guide text, shipped sources, and any export date. It searches for no wording.
- Own-guide markers `16` and `17` are used by the D20 fixtures.

Accepted from the spec's proposed rules on 2026-11-06, after the first Uplink E2E run.

- Whether the app can read a provider's new mailbox is a per-provider flag in the dataset manifest, like the send flag. Tests never infer it from a real provider's name (GM-21).
- Monitor and finished journey states are at Fastmail, with a GreenMail watch mailbox of their own that `greenmail start` fills with the D09 mail. The unreadable variant is at Proton. They are the shipped providers the app can and cannot read, since scenarios pick only from the shipped list (GM-21). Changed 2026-11-06 (E2E-050).
- D19's and D20's shipped-guide lines are checked in unit tests that load the dataset-local catalog beside the shipped catalog. Their update swaps only the dataset-local part. The E2E walk runs on the shipped catalog and asserts nothing about a shipped guide. No real-domain row gets an own guide (GM-16, GM-31).
- A state that runs a fixed script writes exactly the own guides its dataset lists, on those rows and no other (GM-27, GM-31).
- The manifest keeps each message's full date. Each row's first and last year come from it, and a year near midnight on 31 December is not asserted until its zone is decided (GM-13).
- A split-archive fixture is picked by one part. The other parts sit beside it in the same folder unless the fixture says otherwise (GM-01).
- A contact with two emails appears once in Notify, with the email the card marks preferred, otherwise the first in the card (GM-19, GM-20).
- The Send to Downlink hand-over lists every checklist row, whatever the list is filtered to, as Export does (GM-33).
- The domains sent for a row are its seen domains and its organization domain from the manifest. They are never an address, a personal-mailbox domain, a sending-platform domain, an unseen catalog domain, or another row's domain (GM-33).
- A Downlink state starts with Downlink holding no services, and checks read what Downlink holds after a send (GM-33).

## Real names allowed

Which real public names (services, brands, places, providers) may appear, and why.

- Google, Gmail, Google Takeout, Google Calendar, and Google Contacts may be named, because the stories name them and the user sees them.
- The real Google sender domains for system mail (`accounts.google.com`, `google.com`, and the forwarding-confirmation sender) may appear in service mail only. They are not used as a person's address.
- The providers in the landscape snapshot may be named, such as Proton Mail, Tuta, Fastmail, mailbox.org, and Posteo, because GM-03 lists them and GM-06 guides signup at each one.
- Well-known services may use their real public sender domains, so sender grouping is tested: for example `netflix.com`, `amazon.com`, `github.com`, `paypal.com`, `spotify.com`, `linkedin.com`, `facebookmail.com`, and `substack.com`.
- Each category in GM-14 has at least one real well-known service and at least one invented `.test` service, such as `first-harbor-bank.test`, `city-permits.gov.test`, and `greenleaf-clinic.test`.
- Real banks, government agencies, and health providers may be named only through their public brand and sender domain. Message bodies hold no real account details or real case wording.
- Bulk-mail platforms may appear in list and bounce headers, such as `mailchimp.com` or `sendgrid.net`, so a service behind a sending platform is tested.
- Real cities and countries may appear in addresses, event locations, and time zones.
- No real person may be named, including public figures, Google staff, or provider founders.
- A name the user adds may be a real public brand, because a user adds companies they remember. It carries no domains, addresses, or account details (GM-32).

## Formats that matter

The input and output formats, the public spec for each, and details to confirm by shape check.

- The Takeout archive is a `.zip` or `.tgz`, possibly split into numbered parts. The part naming and the 2 GB or larger split size should be confirmed by shape check.
- The Takeout folder layout (`Takeout/Mail/`, `Takeout/Contacts/`, `Takeout/Calendar/`) and its file names should be confirmed by shape check, including localized names when the account language is not English.
- Mail is mboxrd-style mbox under RFC 4155. Test `From ` separator lines, `>From ` quoting in bodies, CRLF against LF line endings, and a last message with no trailing newline.
- Takeout puts all mail in one mbox, labelled "All mail Including Spam and Trash" or similar. Confirm the name by shape check.
- Gmail labels appear in an `X-Gmail-Labels` header, comma-separated, and may be quoted or contain commas, slashes for nesting, and non-ASCII. Confirm the quoting by shape check.
- System labels include Inbox, Sent, Drafts, Spam, Trash, Important, Starred, Unread, Opened, Archived, Chat, and the Category labels. Test which of them count as folders for GM-07.
- `X-GM-THRID` ties messages to a thread. Test that a thread can span folders.
- Messages follow RFC 5322 headers, with RFC 2047 encoded words in headers and RFC 2045 to 2049 MIME bodies: multipart/alternative, multipart/mixed, multipart/related, nested message/rfc822, base64, quoted-printable, 8bit, and charsets other than UTF-8.
- Newsletters carry List-Id under RFC 2919 and List-Unsubscribe under RFC 2369, and some carry List-Unsubscribe-Post under RFC 8058. Some newsletters carry none of these and must still be found (GM-13).
- Service mail varies in From, Sender, Reply-To, and Return-Path, with subdomains and sending platforms, so grouping by service is tested (GM-14).
- Contacts are vCard. Takeout writes version 3.0 under RFC 2426. Version 4.0 under RFC 6350 and a 2.1 card are also included as edge cases. Test folded lines, multiple EMAIL and TEL entries, the `X-` Google properties, CATEGORIES as groups, embedded PHOTO, and non-ASCII names.
- The contacts file name and whether groups get separate files should be confirmed by shape check.
- Calendars are iCalendar under RFC 5545, one `.ics` per calendar. Test VTIMEZONE, floating and UTC times, all-day events, RRULE with EXDATE and RECURRENCE-ID overrides, attendees, VALARM, long folded lines, and an event with no SUMMARY.
- Calendar file names (named after the calendar or its id) should be confirmed by shape check.
- Filters may come from Takeout or from Gmail's filter export as an Atom XML feed. Which source, and its exact shape, should be confirmed by shape check (GM-12).
- Read-only IMAP follows RFC 9051, with RFC 3501 behavior as the floor, over TLS. It uses Gmail's IMAP extensions (`X-GM-LABELS`, `X-GM-MSGID`, `X-GM-THRID`) from Google's public IMAP extensions page, and the `[Gmail]/` special folders with RFC 6154 special-use flags.
- Writing to the new mailbox uses IMAP APPEND under RFC 9051, with flags and internal dates kept. A fake IMAP server must cover quota-full, a folder-name clash, a dropped connection mid-folder, and a rejected message.
- Contacts and calendars on the new side may go in by CardDAV under RFC 6352, by CalDAV under RFC 4791, or by a file the user imports. The test data must hold vCard and iCal that work for either path.
- The notice is sent by SMTP submission under RFC 6409 and RFC 5321, as an RFC 5322 message from the new address. A fake SMTP server must cover per-recipient rejection, a temporary failure, and an auth failure (GM-20).
- Google's forwarding-confirmation mail and the straggler mail arrive at the new address. Their subject and body shape come from Google's public help pages, using synthetic codes (GM-11, GM-21).
- The checklist export is a Markdown file under CommonMark, or a CSV file whose quoting follows RFC 4180 (GM-27).
- The stories do not set the export's column names, heading layout, byte order mark, or line endings, so test data does not assert them. It checks only what the export contains (GM-27).
- A CSV export is checked by parsing it back. Every name and every guide text survives the round trip unchanged, including line breaks and quotes inside a field. The one exception: a value that starts with `=`, `+`, `-`, or `@` reads back with a leading `'`, so a spreadsheet does not run it as a formula. Ken decided this on 2026-10-29 (GM-27).

## Never

What must not appear in any test data for this plugin.

- No real mailbox, Takeout archive, contacts file, or calendar, in whole or in part. That includes a real one that has been "anonymized".
- No values from Ken's shape check. Only paths, header names, and counts may shape the generator.
- No real `@gmail.com` address, and no address at a real provider domain, for any person.
- No real one-time code, app password, OAuth token, cookie, or forwarding-confirmation code.
- No full card number, real bank account number, real government id, or real medical detail, even if invented to look real.
- No message, contact, or event text copied from a real service's mail. Write short invented wording that has the same structure.
- No real unsubscribe URL, or other link, that would act on a real account if opened. Links to real services point only at their public home or help pages.
- No test data that sends mail to a real address, or forwards to one. Fake SMTP and IMAP servers only.
- No secret or canary in a checklist export, backup, log, or assistant prompt fixture that is meant to pass.
- No seen domain list or service address in an export fixture that is meant to pass (GM-27).
- No link on a section of the user's own guide that would act on a real account. Links point at `.test` pages or at a real service's public help pages (GM-27, GM-31).
- No dataset that needs a model, an AI account, or a network connection to be generated.

## Task tabs and the suggested task

Accepted by Ken on 2026-11-07, from the chunk 34 refresh.

- A dataset-local shipped guide has four tabs. The three-section rule applies to its Change email tab, and every other covered tab has at least one section (GM-16).
- Every v1 guide has at least one uncovered tab. At least one guide has a help link, and at least one has none (GM-16).
- Each covered tab has its own sources and checked date. Dates differ by tab, guide, and version, and a tab unchanged from v1 to v2 keeps its date (GM-16).
- Shipped markers number across the catalog and its tabs, and the manifest records each marker's tab. `-1` to `-9` are Change email, and new tabs start at `10`. Shipped labels go on to `DLPH-LINK-10`, and shipped sources go on to `12` (GM-16, corrected 2026-11-07).
- One own-guide number names one tab of one service. Existing markers are on Change email. D19 uses `5` to `9` for other tabs and added tasks, and D20 uses `18` to `29` (GM-31).
- The manifest records each row's expected suggestion, whether it comes from the guide or the category, and the tab that opens first (GM-34).
- The dataset-local catalog holds one guide whose named suggestion differs from its category default, and one guide that names none (GM-34).
- A suggestion of Other emails or Delete account appears only in a separate catalog variant (GM-34).
- A real-domain row's suggestion is not asserted, since it may come from the shipped catalog (GM-34, GM-27).
- The update note is expected per tab, and the manifest records it per tab (GM-31).
- On Find and Check, the prompt is the shown name, the seen domains, and the name of the task on the tab on screen (GM-29, tightened).
- The search check compares rows with the same request and the same task (GM-29, tightened).
- A shape check of the shipped catalog finds that every named suggestion is Change email or Unsubscribe, and that every tab with steps has a source and a date. It asserts no fact values (GM-16, GM-34).
- A task name the user adds may reach the assistant and the tool stubs, so it never holds a `DLPH-OWN-GUIDE-` marker, a canary, or a mail address (GM-29, GM-31).
- A named suggestion that changes from v1 to v2 appears only in a separate catalog variant, so the v1 and v2 that D19 and D20 use keep the same suggestions (GM-34).
