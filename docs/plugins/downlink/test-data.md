# Downlink test data

Written blind from the overview, stories, flows, and [test-data-rules.md](test-data-rules.md) on 2026-11-04. Process: [test-data-process.md](../../workflow/test-data-process.md).

Updated: 2026-11-05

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

## Datasets

### D1. Fresh start
Covers: DR-01 (before picking a company, opens on Where you live), DR-02.
Starts from: `fresh-install`.

Holds no residence, no companies, and no requests. Today is the default.

A passing run shows the overview saying what the plugin does and opening on Where you live. No count shows a request. The overview help says the plugin never sends anything and that the data stays on this machine. AI is off and no model is present.

### D2. Where you live
Covers: DR-02, all lines.
Starts from: `fresh-install`, `residence-set-no-companies`, `residence-germany-state`.

Holds every EU and EEA member code (the EU 27, plus IS, LI, and NO) and GB.

DE also holds the 16 German states as ISO 3166-2 codes: DE-BW, DE-BY, DE-BE, DE-BB, DE-HB, DE-HH, DE-HE, DE-MV, DE-NI, DE-NW, DE-RP, DE-SL, DE-SN, DE-ST, DE-SH, and DE-TH.

Uncovered codes are CH and US. A follow-on step moves `p-uk` from GB to IE after one request to Bright Kettle was sent on `2026-04-08` under UK GDPR.

A second follow-on step has `p-eu` pick DE and then DE-BY. One request to Bright Kettle is sent on `2026-04-08`. Then she moves from DE-BY to DE-BE.

A passing run shows the following:

- Each covered code names GDPR or UK GDPR and a regulator taken from the shipped row.
- Picking DE asks for a state and lists all 16. No other covered code asks for a state.
- Each German state names GDPR and its own regulator from its shipped row. No two states share a regulator, unless their shipped rows do.
- Moving from DE to another country drops the state. Coming back to DE asks for the state again.
- After the move from DE-BY to DE-BE, the old Bright Kettle request still names GDPR and due date `2026-05-08`, and says it was sent under that law. A new request names GDPR and the DE-BE regulator.
- CH and US get the plain "this version covers only the EU, the EEA, and the UK" message, and a request kept by hand shows no due date.
- After the move, the old request still names UK GDPR, the ICO, and due date `2026-05-08`, and says it was sent under that law.
- A new request names GDPR and the Irish DPC.

### D3. Company list
Covers: DR-03, all lines.
Starts from: `residence-set-no-companies`, `companies-picked`.

The walk runs on the plugin's shipped company list, as shipped (E2E-021). The invented list v1 and v2 below is unit-level data only. It checks ranking, accent folding, the reach warning, and the list update, because this spec cannot know what the shipped list holds.

Unit list v1 and v2:
- Real names with their real public domains, but `.invalid` contacts. Netflix (`netflix.com`, `privacy@netflix.invalid`). Spotify (`spotify.com`, form `https://spotify.invalid/privacy/request`). Amazon (`amazon.de`, `amazon.co.uk`, `amazon.com`, postal only). GitHub, Booking.com, Zalando, Deliveroo, and Tesco.
- Invented companies on `.test`. Bright Kettle (`privacy@brightkettle.test`, form `https://brightkettle.test/privacy/request`). Northwind Parcel (postal only). Lumen Grocer (email only). Fjordline Fitness (form only). Bücherregal (`bücher.test`). Prairie Ledger (`prairieledger.test`), flagged "the law may not reach it".
- Each entry has a checked date. Dates are spread over 2025-01 to 2026-04, and one entry is 30 months old.
- Each entry lists the countries it is relevant to, or `all`.
  - Netflix, Spotify, GitHub, Booking.com, and Bright Kettle are `all`.
  - Deliveroo is GB, IE, FR, BE, and IT. Tesco is GB and IE. Amazon is DE, GB, and IE.
  - Zalando and Bücherregal are DE and AT. Northwind Parcel is DE and AT. Lumen Grocer is IE. Fjordline Fitness is NO.
  - Prairie Ledger has none, which is why it shows the reach warning. List v2 keeps these, and Harbour & Vine is `all`.

List v2 does four things. It changes Bright Kettle's email to `dpo@brightkettle.test`. It removes Lumen Grocer, adds Harbour & Vine (`harbourandvine.test`), and moves every checked date forward.

Before v2 arrives, the user has a request to Bright Kettle marked sent, and Lumen Grocer not started.

The search runs twice, once as `p-uk` (GB) and once as `p-eu` (DE, DE-BY).

A passing run shows these things:
- Walk, from `residence-set-no-companies`: the empty search lists no companies and no list entries.
- Walk: searches for "ionos" and "IoNoS" each find IONOS Cloud Ltd.
- Walk: the rows for 123Greetings.com Inc., 1plusX GmbH, and IONOS Cloud Ltd. each show only the contacts the entry has, plus a checked date.
- Walk, from `companies-picked`: the empty search lists exactly the four companies on the list, the by-hand one included, and no other entry. Typing "ionos" and then clearing the search goes back to the four.
- Walk, from `companies-picked`: picking 123Greetings.com Inc. again opens the list, with a line saying it is already there.
- Walk: the step's help says where the list comes from, that it may be out of date, and that the company's own privacy policy has the last word. The run uses AI off, with no model.
- Unit, on the invented list: searches for "kettle" and "KeTtLe" find Bright Kettle, and fixture S5's searches each find Bücherregal and nothing else.
- Unit, on the invented list: a search for "r" as `p-uk` returns seven companies, Deliveroo and Bright Kettle first, then Northwind Parcel, Lumen Grocer, Fjordline Fitness, Bücherregal, and Prairie Ledger.
- Unit, on the invented list: as `p-eu` the "r" search returns the same seven, with Bright Kettle, Northwind Parcel, and Bücherregal first, then Deliveroo, Lumen Grocer, Fjordline Fitness, and Prairie Ledger. No real company's name in the list contains "r", so a name-only search gives exactly these seven.
- Unit, on the invented list: Prairie Ledger shows the reach warning and can still be added.
- Unit (S1): after v2, the sent request still shows `privacy@brightkettle.test`. What Lumen Grocer shows after v2 (S2) is in Gaps.

### D4. Add a company by hand
Covers: DR-04, all lines.
Starts from: `companies-picked`.

Holds the inputs in fixtures C1 to C14 (see below). Each fixture with a valid contact is typed under a new name, such as "Quillpost". Separately, `p-uk` has a by-hand company "Ashgrove Dental" (`reception@ashgrove.test`) with one request, which carries canary `DLCANARY-D4-1` in its note.

A passing run shows the following:
- Valid inputs save, with an "added by you" mark.
- Each invalid input shows its reason under the field, and Save waits.
- Blank and space-only fields add nothing.
- "  ashgrove DENTAL " opens the existing Ashgrove Dental.
- C5 saves. The quoted local part is accepted.
- C7 shows, under the form field, that a web address starts with https://, and Save waits.
- C13: a 200-character name saves. In its row the name wraps and does not cover the row's buttons. A 201-character and a 500-character name are each refused, with a message under the name, and Save waits.
- Removing Ashgrove Dental asks first and names its one request. After confirming, the company, the request, and `DLCANARY-D4-1` are gone from the plugin's data.

### D5. Hand-over from Uplink
Covers: DR-05, all lines. The Uplink side (GM-33) and the app hand-over (APP-37) are tested elsewhere. This dataset is the payload Downlink receives.
Starts from: `residence-set-no-companies`.

Holds two synthetic payloads of service name and domains only.

Payload 1 has 16 services:
- Netflix with `netflix.com`, which matches by domain.
- "SPOTIFY AB" with `Spotify.com`, mixed case.
- `mail.github.com`, a subdomain.
- Bücherregal sent as `xn--bcher-kva.test`, the Punycode form.
- Bright Kettle, which is already on the list.
- Five invented `.test` services that match nothing, such as `quillpost.test` and `tallyho-tickets.test`.
- One service with an empty domain list.
- One duplicated inside the payload.
- U8 to U11 from the edge-case fixtures.

Payload 2, sent later, holds payload 1 plus three new services.

A negative fixture, U-X, adds extra fields (status, mail count, an address, a guide URL) carrying `DLCANARY-D5-1`.

A passing run shows the following:
- Matched services arrive not started, with the list's contact.
- Unmatched services arrive with no contact and ask for one before a letter can be made.
- Bright Kettle and the in-payload duplicate are not added twice.
- Each one says it came from Uplink, with the date.
- Payload 2 adds only the three new ones.
- From U-X, only names and domains are kept, and `DLCANARY-D5-1` is nowhere in the plugin's data.
- `mail.github.com` (U3) and `mail.amazon.co.uk` (U9) take GitHub's and Amazon's contacts by domain.
- U8 takes Tesco's contact by domain, not Deliveroo's by name.
- `ebay.co.uk` (U10) and `notbrightkettle.test` (U11) match nothing and ask for a contact.
- U5, run on its own, takes Netflix's contact by name, because its domain matches nothing.

### D6. Choose and write the letter
Covers: DR-06, DR-07, all lines.
Starts from: `companies-picked`.

The walk runs on the shipped company list, from `companies-picked`. `p-uk` asks the following:
- 123Greetings.com Inc.: access only.
- 1plusX GmbH: access, erasure, and objection in one letter.
- IONOS Cloud Ltd.: a correction. What is wrong is "SYNTHETIC: postal town recorded as Hamelin". What it should say is "SYNTHETIC: Hameln DLCANARY-D6-1".

The details given for 123Greetings.com Inc. are name, `m.kuehn+shop@example.org`, and `TEST-CUST-000417`.

A passing run shows the following:
- Access is suggested first, and each choice has its "gets you" and "does not" lines.
- The 1plusX GmbH letter names all three requests.
- Each letter's first line is today's date, 14 May 2026, above the greeting. The letter also carries the company and the deadline in words.
- The details are kept for a second 123Greetings.com Inc. letter. For 1plusX GmbH they are offered, not filled.
- An edit that adds `DLCANARY-D6-2` is kept. "Use the template" restores the template text, and the canary is no longer in the current letter.
- A letter with the account left blank names the blank and still lets the user go on.
- A second access request to 123Greetings.com Inc., made later, is its own request with its own dates.

### D7. Send it yourself
Covers: DR-08, all lines.
Starts from: `letter-drafted-unsent`.

There are three companies, one per channel: Lumen Grocer (email only), Fjordline Fitness (form only), and Northwind Parcel (post only). Bright Kettle has all three. The fake mail app, browser, and save dialog record what they receive.

Fixture L1 goes to Bright Kettle by email. The fake clipboard records what is copied.

A passing run shows the following:
- Only the channels a company has are offered.
- The fake mail app gets a `mailto:` addressed to the company's privacy email, with the subject and body encoded per RFC 6068, including `ł`, `ü`, and line breaks.
- The fake browser gets the form URL.
- The post route offers copy and save only.
- Nothing is sent over the network.
- Marking sent defaults to `2026-05-14`. Correcting it to `2026-05-11` moves the due date from `2026-06-15` (14 June is a Sunday, so it moves to Monday) to `2026-06-11`.
- The letter as it was at marking is kept. A later edit does not change it.
- For L1, the fake mail app gets a `mailto:` with the subject and no body. The fake clipboard already holds the full letter, and a line says to paste it.
- For L3, the draft is never cut short. It holds either the whole letter or the subject only, with the letter copied.
- The step's help says to keep the company's reply or receipt, and that a reference number is worth noting.

### D8. Deadlines
Covers: DR-09, all lines. DR-01 (the late line).
Starts from: `deadline-fixtures-loaded`.

Holds fixtures T1 to T18, except T16, which covers DR-11 (see below). Each is one request with a sent date, a channel, a today value, and the due date expected under both readings: plain calendar month, and shifted to the next working day.

A passing run shows the following:
- Each request's due date matches the reading in its shipped law row.
- Days left are counted from the fixed today.
- The rule is shown in words.
- T1 is due `2026-05-08`, not `2026-05-09`. This proves the day received is day one.
- In T11, the guessed received date is the sent date plus the days in the shipped law row. It is marked as a guess, and the due date counts from it.
- T18's changed received date moves the due date.
- T15's due date moves no later than `2026-04-30`, and the request says it was extended and why.
- The step's help says what the deadline is, when a company may extend it, and what the user can do when it passes.
- A request past its due date with no answer shows late on the request and on the overview.

### D9. Record what happened, and the ID check
Covers: DR-10, DR-11, all lines.
Starts from: `history-paths-loaded`.

`p-uk` has nine requests, each walked through one event path. Today is `2026-05-14`.
- R1. Sent `2026-04-08`, acknowledged `2026-04-09` with note `DLCANARY-D9-1`.
- R2. Sent `2026-03-02`. ID asked `2026-03-09`. Paused, and not late on today, although the original due date `2026-04-02` has passed.
- R3. Same as R2, plus proof sent `2026-03-20`, so due `2026-04-20` and late on today.
- R4. Sent `2026-03-16`, extended by the company to `2026-06-12`, within the law's three months to `2026-06-16`.
- R5. Sent `2026-03-16`, extended by the company to `2026-07-31`. The date is kept, and the request says the law allows only up to `2026-06-16`.
- R6. Access, answered in part `2026-04-30`. Ticked: the copy and the purposes. Not ticked: recipients, retention, source, and rights. A reminder is offered.
- R7. Answered in full `2026-05-02`. All six ticked.
- R8. Refused `2026-04-22`. Reason "SYNTHETIC: cannot identify you DLCANARY-D9-2". A complaint is offered.
- R9. Sent `2026-03-02`. ID asked `2026-03-09`, with a note quoting a request for a passport scan, `DLCANARY-D9-3`. The "this asks for too much" reply is marked sent. The date defaults to `2026-05-14` and is corrected to `2026-03-12`. No proof is sent.
- Company reference `TEST-REF-88123` is on R6. A later letter to that company includes it.

A passing run shows the following:
- The full status list is there, and late can never be picked.
- Each event shows its date and note, in order.
- The ID screen says a reply from the address used with the company, or logging into the account, is usually enough.
  - It says a company should ask only for what it needs, and that a passport or ID card is rarely needed for an online account.
  - It offers the "this goes too far" reply, which the user copies or opens as a draft and sends themself.
- R2 and R9 each say the deadline is paused. Neither shows late on today, and neither shows a due date counted from the sent date.
- In R9, the reply sent on `2026-03-12` is in the history after the ID request of `2026-03-09`, with its date. The deadline stays paused, and R9 is still waiting on the user's ID.
- In R3, the deadline starts again from the proof date `2026-03-20`, by the shipped law row's rule, and does not count from the sent date or the ID request.
- The step's help says what an ID check does to the deadline, and what to do if the request seems too much. The step finishes with AI off.
- Nothing is sent over the network when the reply is marked sent. The reply text holds no ID details and no `DLCANARY-D9-3`.
- There is no upload or attach control, and nothing ID-shaped is kept.
- The help says to keep files and replies yourself.

### D10. Reminder and complaint
Covers: DR-12, DR-13, all lines.
Starts from: `late-no-reply`, `reminder-sent-two-weeks`.

`p-eu` and `p-uk` each have four requests. Today is `2026-05-14`.
- F1. Late, no reply. Sent `2026-03-30`, due `2026-04-30`.
- F2. Answered in part, with a reminder sent `2026-04-27`. That is 17 days ago, so a complaint is suggested.
- F3. Answered in part, with a reminder sent `2026-05-07`. That is 7 days ago, so a complaint is not suggested yet but can be opened.
- F4. Refused.

A passing run shows the following:
- A reminder is offered on F1 and on answered in part. It names the first request's date, its due date, and, for the part answer, the unticked items.
- Marking the reminder sent leaves the due date unchanged and says the deadline has passed.
- A complaint is offered on F1, F2, and F4. It is addressed to the persona's regulator from the shipped row, and holds every history date. It lists the letters the plugin has copies of, separately from what the user keeps.
- Regulator reference `TEST-REG-20417` is kept.
- No attachment is made.

### D11. Close, reopen, check later
Covers: DR-14, DR-15, all lines.
Starts from: `closed-erasure-check-due`.
- K1. Access, closed done `2026-05-01`.
- K2. Late, closed given up `2026-05-10`, with note `DLCANARY-D11-1`.
- K3. Erasure, closed done `2025-11-12`, check at the default six months, `2026-05-12`. Due on today.
- K4. Erasure, closed done `2026-02-27`, check `2026-08-27`. Not due.
- K5. Erasure, closed done `2026-03-31`. The six-month default lands on `2026-09-30`, the month-end case.
- K6. Erasure, closed done, check set to none.
- K7. Answered in part, closed, then reopened. It returns to answered in part.

A passing run shows the following:
- K1 and K2 leave the open counts.
- K2 leaves the late list, and shows under the closed filter with its history.
- The overview lists the K3 check as due.
- K3's check offers a new access request to the same company, with details filled in.
- Moving K4's check, and dropping it, both work.
- No notification fires with the app closed. The test only checks that nothing is scheduled outside the app.

### D12. Mixed overview
Covers: DR-01, all lines.
Starts from: `due-within-seven-days`.

`p-uk`, small profile, today `2026-05-14`.
- O1. Sent `2026-03-30`, due `2026-04-30`, late 14 days. This is the most late.
- O2. Sent `2026-04-08`, due `2026-05-08`, late 6 days.
- O3. Answered in part and late. It counts as late, not as answered in part.
- O4. Sent `2026-04-20`, due `2026-05-20`, 6 days left.
- O5. Sent `2026-04-14`, due `2026-05-14`, due today. Not late.
- O6. Sent `2026-04-21`, due `2026-05-21`, 7 days out. This is the boundary.
- O7. Sent `2026-05-04`, due `2026-06-04`.
- O8 and O9. Not sent.
- O10. Waiting on ID.
- O11. Closed done.
- O12. Closed given up, past due.

A passing run shows the following:
- Block counts and status counts follow the four-block table.
- O1, O2, and O3 are listed as late, with company, kind, and due date. O11 and O12 are not.
- O4 and O5 are listed as due within seven days.
- The suggested step is O1.

Then, with no data change, today is set to `2026-05-21`:
- O4 is now late. This proves late is worked out on open.

A third pass with no late and nothing due suggests O8. A fourth with nothing unsent suggests picking a company.

### D13. Export
Covers: DR-16, all lines.
Starts from: `export-ready`.

Uses the medium profile plus fixture X1 to X13 rows. Export runs through the fake save dialog to a scratch path.

A passing run shows the following:
- A UTF-8 file per RFC 4180 with a header row, for all requests and for one.
- Multi-line letters, commas, double quotes, Greek, Arabic, emoji, and combining marks round-trip.
- Cells starting with `=`, `+`, `-`, or `@` do not run as formulas.
- Every canary placed in notes and letters appears in the export, and the D18 reply canary does not.
- The file goes only to the chosen path. There is no network activity.
- The full export has one row per request, plus the header. A single-request export has one row.
- A request with a request letter, a reminder, and a complaint holds all three as sent, in its one row.
- In X11, the history is in date order, not the order it was entered.

### D14. Remove
Covers: DR-17, all lines. DR-04 (remove line).
Starts from: `remove-ready`.

`p-uk` has Bright Kettle with three requests: one not sent, one sent, one closed. Canaries `DLCANARY-D14-1` to `-6` are spread across letters, notes, details, and the reference. Lumen Grocer has one request.

A passing run shows the following:
- Removing the sent request asks first. After confirming, its canaries are gone from the plugin's data on disk, and the help says a sent letter is not unsent.
- Removing Bright Kettle says three requests go with it, then removes all of them and their canaries.
- Lumen Grocer is untouched.
- Deleting everything is left to the app (APP-08) and is not tested here.

### D15. AI off
Covers: the AI-off line of every story, and the DR-18 to DR-20 intro.
Starts from: `due-within-seven-days`.

Uses the D12 state with AI off and no model files present.

A passing run shows every step from D1 to D14 finishing, and no AI control on any step. Turning AI on and then off returns to the same step with the work unchanged.

### D16. AI assistant, with the fake model
Covers: DR-18, DR-19, DR-20, all lines. This data is only what the assistant is shown.
Starts from: `ai-on-answered-in-part`.

Uses the R6 state from D9, AI on, and the fake model that returns fixed text.
- A1. A pasted reply of about 3,000 characters. It is "SYNTHETIC" company reply text that covers the copy, purposes, and retention, and carries `DLCANARY-D16-1`. The fake answers "answered: copy, purposes, retention. Missing: recipients, source, rights. This is a reading, not a ruling."
- A2. A described reply of one line.
- A3. Empty paste, and a paste of 200,000 characters.
- A4. The suggested prompts for the waiting step. The fake answer says it is not legal advice.
- A5. A reword request "make it friendlier DLCANARY-D16-2". The fake returns a letter that drops the erasure request.
- A6. The fake returns a letter that drops the deadline.
- A7. The fake returns a letter that keeps both.

A passing run shows the following:
- The ticks and the status are unchanged after A1.
- `DLCANARY-D16-1` is nowhere on disk afterwards.
- The reword warning shows before the run, and the reworded letter shows beside the user's own.
- Nothing changes until Use this.
- A5 and A6 each warn before sending. A7 does not.
- "Use the template" stays one click away.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| T1 | Email, sent `2026-04-08`. Plain due `2026-05-08` (Fri). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T2 | Sent `2026-01-31`. No 31 February: plain `2026-02-28` (Sat), shifted `2026-03-02` (Mon). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T3 | Sent `2028-01-31`. Leap year: due `2028-02-29` (Tue). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T4 | Sent `2028-02-29`. Due `2028-03-29` (Wed). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T5 | Sent `2026-12-31`, the last day of the year. Plain `2027-01-31` (Sun), shifted `2027-02-01` (Mon). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T6 | Sent `2026-03-29`, the EU spring clock change. Due `2026-04-29`. No off-by-one. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T7 | Sent `2026-10-25`, the EU autumn clock change. Due `2026-11-25`. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T8 | `p-uk` sent `2026-04-25` (Sat). Due `2026-05-25`, a UK bank holiday, which the first pass does not move. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T9 | Clock fixed at `2026-03-29T00:30` Europe/Berlin, which is still 28 March in UTC. Today must be 29 March. | DR-01, DR-09 | unit |
| T10 | Clock fixed at `2026-05-14T23:59` Pacific/Auckland against a request due `2026-05-14`. Not late until the local date passes. | DR-01, DR-09 | unit |
| T11 | Post, sent `2026-06-01`, no arrival date. Received is the sent date plus the shipped row's guess days, marked as a guess. Due is one month from that. | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T12 | Post, sent `2026-06-01`, arrival entered `2026-06-04`. Due `2026-07-04` (plain). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| T13 | Post, arrival entered before the sent date. | DR-09, Gaps | date at `sent-waiting`, then Mark sent or the arrival date |
| T14 | Sent date in the future. | DR-08, Gaps | date at `sent-waiting`, then Mark sent or the arrival date |
| T15 | Sent `2026-01-31`, extension asked. Law maximum `2026-04-30`. | DR-09, DR-10 | stored in `deadline-fixtures-loaded`, then open its due date |
| T16 | ID asked, then ID asked a second time before the proof. | DR-11 | typed at `waiting-on-id`, then mark a second ID request |
| T17 | A deliberately broken law row with no guess days for post. Request as in T11. | DR-09, Gaps | unit |
| T18 | Web form, sent `2026-04-08`, received changed to `2026-04-10`. Plain due `2026-05-10` (Sun), shifted `2026-05-11` (Mon). | DR-09 | stored in `deadline-fixtures-loaded`, then open its due date |
| C1 | Name only, no contact. Save waits. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C2 | Name and space-only email. Nothing added. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C3 | `privacy@` and `privacy.brightkettle.test`. Not an address. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C4 | `dpo+dsar@eu.brightkettle.test`, a plus tag and a subdomain. Valid. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C5 | `"data protection"@quillpost.test`, a quoted local part. Valid per RFC 5322, and accepted. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C6 | `privacy@brightkettle.invalid`. Shape-valid, on a domain that must never resolve. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C7 | Form `http://brightkettle.test/privacy`, not https. Refused, with the message that a web address starts with https://. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C8 | Form `brightkettle.test/privacy`, a bare domain. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C9 | Form `javascript:alert(1)`. Rejected. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C10 | Form `https://bücher.test/datenschutz`, an IDN. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C11 | Postal address only, 6 lines, with `ł` and `ß`. | DR-04, DR-07 | typed at `companies-picked`, then Add a company by hand |
| C12 | Name `  ashgrove DENTAL `, which matches the by-hand company on the list. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C13 | Names of 200, 201, and 500 characters, a name of 200 characters made of `ł` and `ß`, and a name of a single emoji. 200 saves and wraps in its row; 201 and 500 are refused with a message. | DR-04 | typed at `companies-picked`, then Add a company by hand |
| C14 | A name that starts with `=SUM(` and a note that starts with `@`. | DR-04, DR-16 | typed at `companies-picked`, then Add a company by hand and a note, then Export |
| N1 | Name variants: Greek, Irish fada, Polish, Arabic right-to-left, combining marks (`e` plus U+0301). | DR-07, DR-16 | typed at `companies-picked`, then the name field of the letter |
| L1 | A letter edited to 20,000 characters. The `mailto:` passes about 2,000 characters. | DR-07, DR-08 | typed at `letter-drafted-unsent`, then edit the letter and Send it yourself |
| L2 | A letter with emoji, right-to-left text, and CRLF and LF mixed. | DR-07, DR-08, DR-16 | typed at `letter-drafted-unsent`, then edit the letter and Send it yourself |
| L3 | A letter that is short in characters but, being mostly Greek and Polish, is about 2,000 characters long once percent-encoded. | DR-08, Gaps | typed at `letter-drafted-unsent`, then edit the letter and Send it yourself |
| U1 | `netflix.com` against the list's `netflix.com`. Match. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U2 | `Spotify.com`, mixed case. Match. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U3 | `mail.github.com`, a subdomain of a list domain. Matches GitHub by registered domain. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U4 | `xn--bcher-kva.test` against a list entry `bücher.test`. Match. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U5 | "Netflix" with `netflix.test`. No domain matches, so the name matches Netflix. Run on its own. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U6 | An empty domain list. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U7 | A duplicate inside one payload. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U8 | "Deliveroo" with `tesco.com`. The domain matches Tesco and the name matches Deliveroo. The domain wins. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U9 | `mail.amazon.co.uk`, under a two-part public suffix. Matches Amazon (`amazon.co.uk`). | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U10 | `ebay.co.uk`. It shares only the public suffix `co.uk` with Amazon. No match. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U11 | `notbrightkettle.test`. It ends with `brightkettle.test` as a string, but its registered domain is different. No match. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U-X | Extra fields carrying `DLCANARY-D5-1`. Must not be kept. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| S1 | List v2 changes the contact of a company with a sent request. | DR-03 | unit |
| S2 | List v2 drops a company the user picked. | DR-03, Gaps | unit |
| S3 | A list entry with a checked date 30 months old. | DR-03 | unit |
| S4 | A broken shipped law row with no regulator. Used only to show the plugin fails plainly. | DR-02, DR-13 | unit |
| W1 | DE picked and no state chosen. The plugin does not take the residence as set, so no request can get a due date or a regulator. | DR-02, Gaps | typed at `fresh-install`, then pick DE and stop before the state |
| W2 | A shipped DE row with no regulator for one state. The plugin fails plainly for that state only, like S4. | DR-02, DR-13 | unit |
| S5 | Searches for "bucher", "BÜCHER", and NFD `bu` + U+0308 + `cher`, against the list's NFC `Bücherregal`. Each finds it. | DR-03 | unit |
| S6 | A list entry with no relevance field at all. It is still found by name. Where it ranks is in Gaps. | DR-03, Gaps | unit |
| X1 to X10 | Export rows: a multi-line letter, an embedded `"`, a comma, each formula prefix, a 20,000-character letter, an empty note, and a closed request. | DR-16 | stored in `export-ready`, then Export |
| X11 | A request whose events were entered out of order: acknowledged entered after answered, and the sent date corrected last. | DR-16 | stored in `export-ready`, then Export |
| X12 | Two events on the same date. | DR-16, Gaps | stored in `export-ready`, then Export |
| X13 | One request with three letters as sent, each 20,000 characters. | DR-16, Gaps | stored in `export-ready`, then Export |

## Journey states

- `fresh-install`. Nothing set. This is D1.
- `residence-uncovered`. `p-out` set to CH, with one request kept by hand and no due date.
- `residence-set-no-companies`. `p-uk` set to GB, with no companies.
- `residence-germany-state`. `p-eu` set to DE and DE-BY, with no companies.
- `residence-germany-moved`. The D2 Germany step after the move to DE-BE, with one sent request made under DE-BY.
- `companies-picked`. Three list companies and one by-hand company, all not started.
- `uplink-handover-received`. D5 payload 1 applied, with five companies asking for a contact.
- `letter-drafted-unsent`. The Bright Kettle access letter filled in, not marked sent.
- `sent-waiting`. One request sent `2026-04-20`, due `2026-05-20`.
- `due-within-seven-days`. The D12 state, today `2026-05-14`.
- `late-no-reply`. F1 from D10.
- `waiting-on-id`. R2 from D9.
- `id-reply-sent`. R9 from D9. ID asked, the too-far reply marked sent `2026-03-12`, and the deadline still paused.
- `extended-beyond-law`. R5 from D9.
- `answered-in-part`. R6 from D9, with the reference noted.
- `refused`. R8 from D9.
- `reminder-sent-two-weeks`. F2 from D10.
- `complaint-sent`. F2 with a complaint marked sent and `TEST-REG-20417` noted.
- `closed-erasure-check-due`. K3 from D11.
- `mixed-overview-medium`. The medium profile, today `2026-05-14`.
- `ai-on-answered-in-part`. R6 with AI on and the fake model.
- `deadline-fixtures-loaded`. `p-uk` and `p-eu` set, requests T1 to T18 seeded with their sent dates and channels, clock fixed at the default today.
- `history-paths-loaded`. `p-uk` set to GB, today `2026-05-14`, requests R1 to R9 from D9 seeded with their events and canaries.
- `export-ready`. The medium profile plus rows X1 to X13, today `2026-05-14`.
- `remove-ready`. `p-uk` with Bright Kettle (three requests: not sent, sent, closed) and Lumen Grocer (one request), canaries `DLCANARY-D14-1` to `-6` in place.

## Gaps

- The deadline rule is shipped data still under legal reading. The stories do not say whether a deadline that falls on a weekend or public holiday moves, or whose holidays count for each country. T2, T5, and T8 carry both values until the law rows settle it.
- The ICO also starts the clock when a fee is paid, where a fee is allowed. No story has a fee, so there is no fixture.
- Whether day seven counts as "in the next seven days" is not said. O6 sits on that line.
- An arrival date before the sent date (T13), and a sent date in the future (T14), have no stated behavior.
- What happens to a company the user picked when a newer list drops it (S2) is not said.
- DR-11 does not say how a second ID request before the proof works (T16).
- Where each letter and history entry sits within a row (own columns, or one cell) is not said. D13 asserts that each is present, as sent, and in order. In X13, three 20,000-character letters in one cell would pass a spreadsheet's 32,767-character cell limit, and the story says a spreadsheet opens the file.
- The length that counts as too long for a mail draft is not given, nor whether it is measured before or after encoding (L3). D7 asserts only that a draft is never cut short.
- What a law row with no guess days for post does (T17) is not said.
- The order of two events on the same date in the export (X12) is not said.
- Which contact a service takes when its domains match two different list entries is not said. There is no fixture until it is.
- Whether search treats `ß` as `ss`, or `ø` as `o`, is not said. Neither is an accent under Unicode decomposition.
- The Uplink payload's exact shape is defined by the app hand-over, which this spec cannot read. D5 describes content only.
- The overview's block counts for closed requests, and for a check that is due, are not said beyond "leaves the counts of open requests".
- When the user moves from one German state to another, DR-02 says a sent request keeps its law and due date. It does not say whether a complaint about that request (DR-13) goes to the old state's regulator or the new one. D2 asserts only the law and the due date.
- DR-02 does not say what happens when DE is picked and no state is chosen yet (W1).
- Some German companies answer to the federal regulator, not a state one, for example in telecoms or post. The stories name only state regulators, so there is no fixture for that.
- DR-03 does not give the order inside each group, so tests assert only the group order.
- DR-03 does not say what the empty search shows when my list is empty. Tests assert only that no list entry appears.
- DR-03 does not say whether a search of only spaces counts as empty.
- DR-03 does not say where an entry with no relevance data ranks (S6).
- DR-11 does not say how the deadline starts again when the company accepts the too-far reply and asks for no other proof. The only restart it names is marking proof sent. R9 asserts only that the deadline stays paused.
- DR-11 does not say whether a too-far reply marked after the proof was already sent is allowed, or what it does to the restarted deadline. There is no fixture until it is.
- This spec cannot see the shipped company list. Until a shipped entry with an accent, the reach warning, or no relevance data is named, accent folding, the reach warning, and S6 are unit checks only.
- DR-03 does not say whether a row shows which countries it is relevant to, so the group order and "nothing is hidden" are unit checks on the invented list.
- D5 still names companies only the invented list has. DR-05 did not change, so it waits for its next refresh.
