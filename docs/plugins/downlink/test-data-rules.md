# Downlink test-data rules

Rules the test-data designer follows for this plugin, on top of the generic rules. Accepted 2026-11-04, with the rules the first spec proposed.

## Personal data this plugin touches
The kinds of real data the plugin handles in use, so the synthetic data covers each kind and never copies a real one.

- The user's country of residence, which picks the law, the deadlines, and the regulator.
- The user's full name, as it goes into a letter.
- The email address, postal address, or account name the user has with each company.
- Customer numbers, account ids, and other references the user adds to a letter.
- Reference numbers a company or a regulator gives back.
- Correction content: what is wrong about the user and what it should say. In use, this can be sensitive.
- Free-text notes on status changes, closes, and refusal reasons.
- Every letter as sent: requests, reminders, ID-check replies, and complaints, with the user's details in them.
- Dates for each request: sent, received, acknowledged, ID asked, ID sent, extended, answered, closed, and the check date.
- Reply text the user pastes for the AI completeness check (DR-18). This must never be kept.
- Service names and domains handed over from Uplink (DR-05).
- The export file, which holds all of the above (DR-16).

## Placeholders
The exact stand-ins to use: addresses, names, numbers, ids, secrets, and canary tokens.

- User emails go on `example.com`, `example.org`, or `example.net`, one address per persona per company where the story needs it, such as `rhea.marlow+shop@example.com`.
- Names are invented, and must not be a known public figure. Include names with diacritics and non-Latin scripts, such as Polish, German, Greek, and Irish forms.
- Postal addresses use invented streets and towns in real covered countries. Postcodes have a valid-looking shape but are invented. UK postcodes use the `ZZ99` area.
- UK phone numbers, where one appears, come from Ofcom's drama range `07700 900000` to `07700 900999`. Other countries use an obviously invented pattern.
- Customer numbers and account ids start with `TEST-`, such as `TEST-CUST-000417`.
- Company references start with `TEST-REF-`, and regulator references with `TEST-REG-`.
- Invented companies use `.test` domains, with privacy contacts such as `privacy@brightkettle.test` and forms at `https://brightkettle.test/privacy/request`.
- A company that should fail contact validation uses `.invalid`.
- Canary tokens look like `DLCANARY-<dataset>-<n>`. They go in notes, correction text, pasted reply text, and letter edits, to prove what is kept, exported, deleted, or never stored.
- Pasted reply text for DR-18 always carries a canary. A passing run finds it nowhere on disk after the answer.
- Invented sensitive text, in corrections, refusal reasons, and pasted replies, starts with `SYNTHETIC:`.
- Postcodes outside the UK use the country's real shape with an obviously invented value, such as `99999` for DE.
- German states are ISO 3166-2 subdivision codes, such as `DE-BY`. Fixtures include all 16.

## Generation
How data is produced: seeds, manifests, fixed personas, fakes, and what stays opt-in.

- Each dataset has a fixed default seed and a manifest. The manifest lists each persona, company, request, its dates, and the stories it covers.
- "Today" is a fixed, injected date for each dataset, so deadlines and late states repeat. No dataset depends on the real clock.
- Request histories are generated relative to that fixed today, so a dataset can place requests that are due in seven days, late, paused, extended, or closed.
- A small fixed set of personas is reused across datasets, one per covered region type: an EU country, an EEA non-EU country, the UK, and one uncovered country.
- The company list fixture is synthetic. It mixes real service names and domains with invented `.test` companies, and has an older and a newer version for the list update (DR-03). It is for unit tests only. End-to-end scenarios seed the plugin's shipped company list as shipped (E2E-021, accepted 2026-11-05).
- The Uplink hand-over is a synthetic payload of service names and domains only. Test data never reads a real Uplink checklist.
- The mail-app draft, the browser, and the file save dialog are fakes that record what they were given. Nothing opens a real mail client or a real web page in a test.
- The AI model is a fake that returns fixed text. A real local model is opt-in and never runs by default.
- Shipped law rows (laws, deadline rules, regulators) are used as shipped. Test data does not invent a law or a regulator, except a deliberately broken row in an edge-case fixture.
- The default seed is `4417`, and the default today is `2026-05-14` in `Europe/Berlin`.
- Each fixed clock carries a time zone as well as a date.
- Size profile counts are fixed as in the spec. A change to them is a spec change.
- A canary scan covers the plugin's stored data, the app's logs, temporary files, and any export, after each step that must not keep something.
- Uplink payload fixtures carry only name and domains. One negative fixture with extra fields proves they are dropped.
- The fake mail app and fake browser fail the test if they receive any address or URL not on a reserved, `.test`, or `.invalid` domain.
- Regulator contacts come from the shipped law rows and go only to the fake browser or mail app. A test never opens one.
- The no-notification check for DR-15 asserts only that nothing is scheduled outside the app. It never waits on the real clock.
- Export files go only to a scratch directory chosen per run.
- A fake model answer that names the assistant's checks always includes the "reading, not a ruling" or "not legal advice" line. A test that removes it is negative only.
- The clipboard is a fake that records what was copied. A test never reads or writes the real clipboard.
- The guess days for post are read from the shipped law row. Only the broken-row fixture fixes a number.
- A state's regulator comes from its shipped row. Test data never assumes which state authority covers companies.
- Every dataset names the journey state it starts from, and a seeded state may stand in for clicking through earlier steps. Accepted 2026-11-05.

## Real names allowed
Which real public names (services, brands, places, providers) may appear, and why.

- Real company and service names and their public domains, such as `netflix.com` or `spotify.com`, so domain and name matching against the list can be tested (DR-03, DR-05).
- Real countries and their ISO codes, because the law choice depends on them (DR-02).
- The laws by name: GDPR and UK GDPR, with their article numbers.
- Real regulators by name, such as the ICO, CNIL, or the Irish DPC, because the shipped law data names them (DR-13).
- Real companies in fixtures get invented contacts on `.invalid`, never their real privacy email, form, or postal address.
- Real German state names and their regulators may appear by name, as for countries and national regulators.

## Formats that matter
The input and output formats, the public spec for each, and details to confirm by shape check.

- Export: CSV per RFC 4180, in UTF-8. Confirm the header row, quoted commas, quotes, and line breaks inside multi-line letters, and non-Latin names that open correctly in a spreadsheet.
- Export cells that start with `=`, `+`, `-`, or `@` must not run as formulas in a spreadsheet. Fixtures include notes and names that start with each one.
- Mail draft: a `mailto:` URI per RFC 6068. Confirm the encoding of the subject and body, line breaks, non-ASCII text, and a long letter near common URI length limits.
- Email addresses entered by hand are checked as an addr-spec under RFC 5322 section 3.4.1. Fixtures include near misses, and valid but unusual forms such as plus tags and subdomains.
- Web form addresses are `https` URLs per RFC 3986. Fixtures include `http`, a bare domain, a `javascript:` scheme, and internationalized domains per RFC 5890.
- Uplink domains include an internationalized domain and its punycode form, a subdomain, and mixed case. Matching should treat them as the same company where the story says so.
- Dates are calendar dates in ISO 8601 form. Deadline fixtures cover month ends (31 January plus one month), 29 February, a send on the last day of the year, and the European daylight saving switches.
- Countries are ISO 3166-1 alpha-2 codes. They include every EU and EEA member and the UK, plus at least one uncovered country.
- Letters are plain UTF-8 text. Fixtures include right-to-left text, emoji, combining marks, and very long fields.
- Deadline fixtures record both the plain calendar-month due date and the next-working-day one. The test asserts the one the shipped law row picks.
- Public holiday fixtures use only holidays that are published and fixed for the year used, such as the UK late May bank holiday 2026.
- Domain matching fixtures use the Public Suffix List as published. Trap domains on a real top-level domain use a real service's public domain. Otherwise they go on `.test`, never an invented name on a real top-level domain.
- Export fixtures include one request whose letters together pass 32,767 characters, the spreadsheet cell limit.

## Never
What must not appear in any test data for this plugin.

- A real person's name, address, email, phone, account, or customer number.
- A real company's privacy email, form URL, or postal address as a contact, in any fixture that could be sent or opened.
- A real or format-valid passport, ID card, national ID, or tax number. No image or file of an ID document.
- Real health, financial, or other special-category data, even in correction text. Invented sensitive text is labelled as synthetic.
- Real reply text copied from a company, or real regulator correspondence or reference numbers.
- Any test that sends mail, submits a web form, or contacts a regulator or company.
- A fixture that relies on the real current date.
- A pasted reply, a canary, or an ID detail that survives where the stories say it must not be kept.
