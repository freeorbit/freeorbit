# Downlink test data: core

The rules and spec every area shares. Rules the test-data designer follows for this plugin, on top of the generic rules. Accepted 2026-11-04, with the rules the first spec proposed.

## Rules

### Personal data this plugin touches

The kinds of real data the plugin handles in use, so the synthetic data covers each kind and never copies a real one.

- The user's country of residence, which picks the law, the deadlines, and the regulator. (2026-11-04)
- The user's full name, as it goes into a letter. (2026-11-04)
- The email address, postal address, or account name the user has with each company. (2026-11-04)
- Customer numbers, account ids, and other references the user adds to a letter. (2026-11-04)
- Reference numbers a company or a regulator gives back. (2026-11-04)
- Free-text notes on status changes, closes, and refusal reasons. (2026-11-04)
- Every letter as sent: requests, reminders, ID-check replies, and complaints, with the user's details in them. (2026-11-04)
- Dates for each request: sent, received, acknowledged, ID asked, ID sent, extended, answered, closed, and the check date. (2026-11-04)
- The export file, which holds all of the above (DR-16; 2026-11-04).

### Placeholders

The exact stand-ins to use: addresses, names, numbers, ids, secrets, and canary tokens.

- User emails go on `example.com`, `example.org`, or `example.net`, one address per persona per company where the story needs it, such as `rhea.marlow+shop@example.com`. (2026-11-04)
- Names are invented, and must not be a known public figure. Include names with diacritics and non-Latin scripts, such as Polish, German, Greek, and Irish forms. (2026-11-04)
- Postal addresses use invented streets and towns in real covered countries. Postcodes have a valid-looking shape but are invented. UK postcodes use the `ZZ99` area. (2026-11-04)
- UK phone numbers, where one appears, come from Ofcom's drama range `07700 900000` to `07700 900999`. Other countries use an obviously invented pattern. (2026-11-04)
- Customer numbers and account ids start with `TEST-`, such as `TEST-CUST-000417`. (2026-11-04)
- Company references start with `TEST-REF-`, and regulator references with `TEST-REG-`. (2026-11-04)
- Invented companies use `.test` domains, with privacy contacts such as `privacy@brightkettle.test` and forms at `https://brightkettle.test/privacy/request`. (2026-11-04)
- A company that should fail contact validation uses `.invalid`. (2026-11-04)
- Canary tokens look like `DLCANARY-<dataset>-<n>`. They go in notes, correction text, pasted reply text, and letter edits, to prove what is kept, exported, deleted, or never stored. (2026-11-04)
- Pasted reply text for DR-18 always carries a canary. A passing run finds it nowhere on disk after the answer. (DR-18; 2026-11-04)
- Invented sensitive text, in corrections, refusal reasons, and pasted replies, starts with `SYNTHETIC:`. (2026-11-04)
- Postcodes outside the UK use the country's real shape with an obviously invented value, such as `99999` for DE. (2026-11-04)

### Generation

How data is produced: seeds, manifests, fixed personas, fakes, and what stays opt-in.

- Each dataset has a fixed default seed and a manifest. The manifest lists each persona, company, request, its dates, and the stories it covers. (2026-11-04)
- "Today" is a fixed, injected date for each dataset, so deadlines and late states repeat. No dataset depends on the real clock. (2026-11-04)
- Request histories are generated relative to that fixed today, so a dataset can place requests that are due in seven days, late, paused, extended, or closed. (2026-11-04)
- A small fixed set of personas is reused across datasets, one per covered region type: an EU country, an EEA non-EU country, the UK, and one uncovered country. (2026-11-04)
- The mail-app draft, the browser, and the file save dialog are fakes that record what they were given. Nothing opens a real mail client or a real web page in a test. (2026-11-04)
- Shipped law rows (laws, deadline rules, regulators) are used as shipped. Test data does not invent a law or a regulator, except a deliberately broken row in an edge-case fixture. (2026-11-04)
- The default seed is `4417`, and the default today is `2026-05-14` in `Europe/Berlin`. (2026-11-04)
- Each fixed clock carries a time zone as well as a date. (2026-11-04)
- Size profile counts are fixed as in the spec. A change to them is a spec change. (2026-11-04)
- A canary scan covers the plugin's stored data, the app's logs, temporary files, and any export, after each step that must not keep something. (2026-11-04)
- The fake mail app and fake browser fail the test if they receive any address or URL not on a reserved, `.test`, or `.invalid` domain. (2026-11-04)
- Every dataset names the journey state it starts from, and a seeded state may stand in for clicking through earlier steps. Accepted 2026-11-05. (2026-11-04)

### Real names allowed

Which real public names (services, brands, places, providers) may appear, and why.

- Real company and service names and their public domains, such as `netflix.com` or `spotify.com`, so domain and name matching against the list can be tested (DR-03, DR-05; 2026-11-04).
- Real countries and their ISO codes, because the law choice depends on them (DR-02; 2026-11-04).
- The laws by name: GDPR and UK GDPR, with their article numbers. (2026-11-04)
- Real regulators by name, such as the ICO, CNIL, or the Irish DPC, because the shipped law data names them (DR-13; 2026-11-04).
- Real companies in fixtures get invented contacts on `.invalid`, never their real privacy email, form, or postal address. (2026-11-04)
- Real German state names and their regulators may appear by name, as for countries and national regulators. (2026-11-04)

### Never

What must not appear in any test data for this plugin.

- A real person's name, address, email, phone, account, or customer number. (2026-11-04)
- A real company's privacy email, form URL, or postal address as a contact, in any fixture that could be sent or opened. (2026-11-04)
- A real or format-valid passport, ID card, national ID, or tax number. No image or file of an ID document. (2026-11-04)
- Real health, financial, or other special-category data, even in correction text. Invented sensitive text is labelled as synthetic. (2026-11-04)
- Real reply text copied from a company, or real regulator correspondence or reference numbers. (2026-11-04)
- Any test that sends mail, submits a web form, or contacts a regulator or company. (2026-11-04)
- A fixture that relies on the real current date. (2026-11-04)
- A pasted reply, a canary, or an ID detail that survives where the stories say it must not be kept. (2026-11-04)

## Sources

- GDPR, Regulation (EU) 2016/679, Articles 12(3), 12(6), 15, 16, 17, 21, and 77: https://eur-lex.europa.eu/eli/reg/2016/679/oj
- EDPB Guidelines 01/2022 on the right of access: https://www.edpb.europa.eu/our-work-tools/documents/public-consultations/2022/guidelines-012022-data-subject-rights-right_en
- ICO guidance on the subject access time limit, as summarised publicly. The day received is day one. If the next month has no matching date, the deadline is the last day of that month. A weekend or bank holiday moves it to the next working day. Summaries: https://www.rpc.co.uk/snapshots/data-protection/ico-revises-guidance-on-timescales-for-responding-to-subject-access-requests and https://www.fieldfisher.com/en/services/privacy-security-and-information/privacy-security-and-information-law-blog/whatadifferenceadaymakes
- RFC 4180 (CSV): https://www.rfc-editor.org/rfc/rfc4180
- OWASP, CSV injection: https://owasp.org/www-community/attacks/CSV_Injection
- RFC 6068 (mailto): https://www.rfc-editor.org/rfc/rfc6068
- RFC 5322 section 3.4.1 (addr-spec): https://www.rfc-editor.org/rfc/rfc5322#section-3.4.1
- RFC 3986 (URI): https://www.rfc-editor.org/rfc/rfc3986
- RFC 5890 and RFC 3492 (IDNA, Punycode): https://www.rfc-editor.org/rfc/rfc5890
- RFC 2606 and RFC 6761 (reserved names): https://www.rfc-editor.org/rfc/rfc6761
- ISO 8601 dates, and ISO 3166-1 alpha-2 country codes.
- Ofcom numbers for drama: https://www.ofcom.org.uk/phones-and-broadband/phone-numbers/numbers-for-drama
- Public Suffix List, for registered domains (DR-05): https://publicsuffix.org/
- ICO guidance on the right of access: https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/individual-rights/right-of-access/. The day received is day one, and the deadline is the matching date in the next month, or that month's last day. The page returned 403 to a fetch, so this was confirmed through summaries such as [Fieldfisher](https://www.fieldfisher.com/en/services/privacy-security-and-information/privacy-security-and-information-law-blog/whatadifferenceadaymakes) and [A&L Goodbody](https://www.algoodbody.com/insights-publications/ico-clarifies-time-limit-for-responding-to-subject-access-requests).
- Unicode UAX #15, normalization forms NFC and NFD, for searches that ignore accents.
- Microsoft, Excel specifications and limits: a cell holds at most 32,767 characters.

## Personas

There are four fixed personas, one per region type, and every dataset reuses them. All are invented. Postal addresses are invented streets in real towns, with invented postcodes.

| Id | Name | Lives in | Law and regulator (from shipped rows) | Addresses |
| --- | --- | --- | --- | --- |
| `p-eu` | Małgorzata Kühn-Wiśniewska | DE, state `DE-BY` (Bavaria) | GDPR, the shipped regulator row for DE-BY | `malgorzata.kuehn@example.org`, `m.kuehn+shop@example.org` |
| `p-eea` | Ingrid Ødegård | NO | GDPR (EEA), Datatilsynet row | `ingrid.odegard@example.net` |
| `p-uk` | Rhea Marlow | GB | UK GDPR, ICO | `rhea.marlow@example.com`, `rhea.marlow+shop@example.com`, postcode `ZZ99 3RM`, phone `07700 900417` |
| `p-out` | Lukas Brändli | CH | Not covered | `lukas.braendli@example.com` |

Name variants for the name field go in fixture N1. They include Ελένη Καραγιάννη, Aoife Ní Bhraonáin, and a right-to-left name, نور الهدى.

The everyday user is the default. The power user is the same persona, using copy, edit, and export. There are no Advanced options in this plugin.

## Size profiles

The default seed is `4417`. "Today" is fixed per dataset and never read from the real clock. The default today is `2026-05-14`, a Thursday, with time zone `Europe/Berlin`.

| Profile | Counts | Use |
| --- | --- | --- |
| empty | 0 companies, 0 requests, list v1 with 30 entries | First open, DR-01 and DR-02 |
| small | 1 persona, 12 companies, 16 requests, about 60 history events, list v1 with 30 entries | Every journey state, and manual runs |
| medium | 1 persona, 60 companies, 90 requests, about 450 history events, list v1 and v2 with 300 entries each, an Uplink payload of 40 services | Overview counts, search, the hand-over, and export |
| large | 1 persona, 500 companies, 1,200 requests, about 10,000 history events, list with 5,000 entries, an Uplink payload of 400 services, letters up to 20,000 characters | Load, overview responsiveness, and export size |

Within small and up, statuses are spread as follows.

- Not sent 15%, sent 20%, acknowledged 10%, waiting on ID 5%, extended 5%, answered in full 10%, answered in part 10%, refused 5%, closed done 15%, closed given up 5%.
- Of the sent-type requests, 30% are late on today.
- Request kinds are 50% access, 20% erasure, 15% objection, 5% correction, and 10% more than one kind in one letter.
- Channels are 60% email, 30% web form, and 10% post.

## Journey states

- `companies-picked`. Three list companies and one by-hand company, all not started.
- `sent-waiting`. One request sent `2026-04-20`, due `2026-05-20`.
- `due-within-seven-days`. The D12 state, today `2026-05-14`.
