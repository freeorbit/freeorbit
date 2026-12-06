# Legal reading of Downlink's letters and deadlines

The reading Q-079 and Q-081 ask for, done 2026-12-06 for 0.2.0. It checks what Downlink ships against the law texts and the regulators' own guidance: the two law files ([gdpr.toml](../../plugins/downlink/data/laws/gdpr.toml), [uk-gdpr.toml](../../plugins/downlink/data/laws/uk-gdpr.toml)), the deadline code ([dates.rs](../../plugins/downlink/backend/src/dates.rs), [progress.rs](../../plugins/downlink/backend/src/requests/progress.rs)), and the regulators. This is research by a developer, not legal advice, and nothing here is decided. Ken's answers become decisions.

Each item is **right**, **wrong** (with the exact fix), or **unclear**.

## Summary

| # | Item | GDPR | UK GDPR |
| --- | --- | --- | --- |
| 1 | Counting the month (Q-081) | right | right |
| 2 | Weekends and holidays (Q-081) | wrong: words, and holidays | wrong: words, and holidays |
| 3 | The clock after an ID check | wrong: a pause, not a restart | right: a restart, but from when the proof arrives |
| 4 | The letter's due date for post | wrong | wrong |
| 5 | The extension words | wrong: one word short | wrong: one word short |
| 6 | Request letter, access | right, with three gaps | right, with three gaps |
| 7 | Request letter, erasure | unclear | unclear |
| 8 | Request letter, objection and correction | right | right |
| 9 | The closing paragraph | right | right; could also cite Art. 12A |
| 10 | The ID reply | wrong for post | wrong for post |
| 11 | The reminder | right | wrong: not yet a complaint to the company |
| 12 | The complaint and the regulator chosen | right, with a language gap | right; the ICO's page has moved |
| 13 | Regulator records | wrong: two addresses, one domain, links | right |
| 14 | Three days for post | unclear: a guess the app shows as one | same |

## The deadline (Q-081)

### 1. Counting the month: right

Downlink counts one month from the day the company gets the request, to the same date next month, or that month's last day when it has none ([dates.rs](../../plugins/downlink/backend/src/dates.rs) `due_date`, D-DR-029).

- GDPR Art. 12(3): "without undue delay and in any event within one month of receipt of the request".
- Regulation 1182/71 Art. 3(2)(c): a period in months ends on the day of the last month that "falls on the same date", and where there is none, "the period shall end with the expiry of the last hour of the last day of that month".
- The EDPB applies 1182/71 to access requests (Guidelines 01/2022, para. 160). Its Example 32: a request received on 5 March may be answered "until and including 5 April". Example 33: received on 31 August, due 30 September.
- UK: Art. 12A(1) of the UK GDPR, in force 5 February 2026, makes it "the period of one month beginning with the relevant time". The ICO: "start from the actual date you receive the request ... and count forward to the end of the same date in the following month. Even if you receive the request on a non-working day, you must start from this date", and "A request received on 31 January will run until the end of 28 February (or 29 February in a leap year)."

So the tests T1 to T5 in `dates.rs` match the regulators' own examples.

### 2. Weekends and holidays: wrong in two small ways

Both regulators move a last day that falls on a Saturday, Sunday, or public holiday to the next working day:

- 1182/71 Art. 3(4): "the period shall end with the expiry of the last hour of the following working day". Art. 2(2): working days are "all days other than public holidays, Sundays and Saturdays", and public holidays are those "designated as such in the Member State" (Art. 2(1)).
- EDPB 01/2022, para. 161: "If the last day of this time period falls on a weekend or a public holiday, the controller has until the next working day to respond."
- The ICO: "If the date for responding falls on a weekend or is a public holiday, the deadline moves to the end of the next working day." Its example: received Monday 25 November, due "the end of Friday 27 December", past the two bank holidays.

What Downlink does:

1. **The code moves weekends and ignores holidays** (D-DR-029, test T8). When the due day is a public holiday, the app shows the answer as due, and then late, one working day early, and the letter names that early date. This is the safe direction for nothing: it tells a company it is late when it is not. It happens a few days a year per country, and Easter Monday, Christmas, and New Year's Day make most of them.
2. **The rule's words are ambiguous.** `words` says "If that day is a Saturday or Sunday, it moves to the Monday", where "that day" reads as the day the company gets the request, the only day the sentence names.

Fixes, for Ken to choose:

- **Words (both files), any option:** `words = "One month from the day the company gets your request. If the last day is a Saturday, Sunday, or public holiday, they have until the next working day."`
- **A. Say it, keep the code (recommended).** Keep D-DR-029, and add to the Wait step's help: "Downlink moves a weekend, not a public holiday. If the date it shows is a holiday where the company is, they have one more working day." No new data to keep.
- **B. A day's grace.** Count a request as late only from the second day after the due date. Never early, sometimes a day late, no data.
- **C. Holiday tables.** A list per country, and for Germany per state (state holidays differ, and the law counts the Member State's). 31 lists or more to keep each year, and the company's holidays, not the user's, are the ones that count, which the app does not know.

### 3. The clock after an ID check: GDPR wrong, UK right but for one day

Downlink stops the clock when the company asks for proof, and when the proof is sent it starts a whole new month from the day it went (`id_rule = "restart"`, [progress.rs](../../plugins/downlink/backend/src/requests/progress.rs) `deadline`, DR-11, and the Wait step says "It starts again, one month, from the day you send proof").

- **GDPR.** The law says nothing; the EDPB reads it as a pause, not a restart: "when the controller needs to communicate with the data subject due to the uncertainty regarding the identity of the person making the request there may be a suspension in time until the controller has obtained the information needed from the data subject, provided the controller has asked for additional information without undue delay" (01/2022, para. 159, and Example 31). The same applies when the company asks the person to say which processing the request is about, under Recital 63. So the days used before the company asked still count. A company that asks for ID on day 25 has about 5 days left when the proof arrives, not a new month.
- **UK GDPR.** Since 5 February 2026 the law itself restarts the clock. Art. 12A(2): "'The relevant time' means the latest of the following— (a) when the controller receives the request in question; (b) when the controller receives the information (if any) requested in connection with a request under Article 12(6); (c) when the fee (if any) charged ... is paid." Art. 12(6)(b) lets the company "delay dealing with the request until the identity is confirmed". The ICO: "The timescale for responding to a SAR does not begin until you have received the requested information." So `restart` is right for the UK, counted from when the proof is received. The extension runs from the same new start: the ICO says "three months from the original start date", and the cap in `deadline` does that.
- **UK clarification.** Art. 12A(5) pauses the clock, for access requests only, while the company waits for information it "reasonably requires" to identify what the request is about; the ICO's example adds the days asked-to-answered to the due date. Downlink has no event for this. A company that asks for clarification shows as late a few days early; the user can enter the date the company gives. No change recommended now.

Fix for GDPR: a new `id_rule = "pause"` in [laws.rs](../../plugins/downlink/backend/src/laws.rs), used by `gdpr.toml`. In `deadline`, on `ProofSent` the due date and the cap move later by the days from `IdAsked` to the day the proof reached the company (the proof's day, plus `post_days` when it went by post), and are then moved off a weekend. The Wait step's paused line becomes: "The deadline is paused. When they get your proof, the days left start again." The help adds: "If they asked for proof late, the clock may not have stopped at all." The restart rule and its tests stay for the UK, where the law restarts the clock.

Both laws: the restart counts from the day the proof was sent; for proof by post it should be the day it arrives, as for the letter.

### 4. The letter's due date for post: wrong

The request letter says "within one month of receiving this letter, by {due_date}", and `due_date` is worked out from the day the letter is written ([view.rs](../../plugins/downlink/backend/src/requests/view.rs) `letter_of`, [letter.rs](../../plugins/downlink/backend/src/requests/letter.rs) `compose`). For email and web forms that is the day it arrives. For post, the app itself guesses arrival three days later (`post_days`), so the letter names a date about three days earlier than the law gives, and earlier than the app's own due date for the same request.

Fix: when the request goes by post, work out the letter's date from the written day plus `post_days`, the same guess the Wait step uses, and do the same in `check`, so the reword check looks for that date.

### 5. The extension words: one word short

`extension_words` says "Up to two more months for a complex request, if the company tells you why within the first month." Art. 12(3) allows it "taking into account the complexity and number of the requests", and the company must tell the person "within one month of receipt of the request, together with the reasons for the delay". The EDPB adds that a large company's usual volume is not enough (01/2022, para. 164). The cap of three months from the start is right.

Fix (both files): `extension_words = "Up to two more months if the request is complex or they have many requests, but only if they tell you, with the reasons, within the first month."`

## The letters

The letters adapt datarequests.org's CC0 templates (D-DR-008, D-DR-020). The citations are right: Art. 15 access, 16 correction, 17 erasure, 19 telling recipients, 21(2) objection to marketing, 12(3) the deadline, all checked against the regulation's text on EUR-Lex.

### 6. Access (Art. 15): right, with three gaps

The part asks for confirmation, a copy, the purposes, the kinds of data, recipients, how long it is kept, the source, and automated decisions, which covers Art. 15(1)(a) to (d), (g), (h) and 15(3). Points (e) and (f), the person's rights and the right to complain, are the company's to give unasked, and the answer list already expects them.

Three things the law gives that the letter does not ask for, and a company often leaves out:

1. **Recipients by name.** The EDPB: "the controller is obliged to name the actual recipients, unless it is impossible to identify those recipients" or the request is manifestly unfounded or excessive (01/2022, para. 117, following CJEU C-154/21 Österreichische Post, para. 36).
2. **The logic of automated decisions.** Art. 15(1)(h) gives "meaningful information about the logic involved", and the significance and consequences.
3. **Transfer safeguards.** Art. 15(2): where data goes to a third country, "the appropriate safeguards pursuant to Article 46".

Fix, the access `part` in both files, with "outside the EU" as "outside the UK" in `uk-gdpr.toml`:

```text
Under article 15 of the GDPR, please confirm whether you process personal data about me, and if you do, send me a copy of all of it. Please also tell me the purposes, the kinds of data, who you have shared it with or will share it with, naming each recipient, how long you will keep it, where it came from if not from me, and whether you make automated decisions about me, including profiling, and if you do, how they work and what they mean for me. If you send my data outside the EU, please tell me the safeguards you rely on.
```

### 7. Erasure (Art. 17): unclear

Right: the citation, withdrawing consent (which is the ground in Art. 17(1)(b)), passing the request on under Art. 19, and asking who the recipients are (Art. 19's last sentence gives that on request). `does_not` is right that another law can make them keep data (Art. 17(3)(b)).

Unclear: erasure needs one of the grounds in Art. 17(1). Withdrawn consent covers only data handled on consent. For data a company keeps on its legitimate interests, the ground is an objection under Art. 21(1) "on grounds relating to his or her particular situation" with no overriding grounds (Art. 17(1)(c)), or under Art. 21(2) for marketing. The letter names no such objection, so a company can answer that it keeps the rest on its legitimate interests. datarequests.org's own erasure template has the same shape.

Option: add "I also object, under article 21, to any use of my data based on your legitimate interests, and to any direct marketing." Art. 21(1) asks for reasons from the person's situation, which a template cannot give, so this helps for marketing and less elsewhere. The recommendation is to add it, and to leave the rest as it is.

### 8. Objection and correction: right

- Objection: Art. 21(2) gives the right "at any time" for direct marketing, and 21(3) says the data "shall no longer be processed for such purposes". No reasons are needed, and the letter asks for none.
- Correction: Art. 16 gives "rectification of inaccurate personal data", and Art. 19 the telling of recipients. The letter asks for both.

### 9. The closing paragraph: GDPR right

"Please answer without undue delay, and at the latest within one month of receiving this letter, by {due_date}, as article 12(3) of the GDPR requires. Answering is free of charge. If you need to confirm who I am, ask only for what you need to be sure it is me."

- Art. 12(3) as quoted above. The date is item 4.
- Free: Art. 12(5), and the EDPB says "the first copy is free of charge, even where it considers the cost of reproduction to be high" (01/2022, para. 22). A fee is allowed only for further copies (Art. 15(3)) or a manifestly unfounded or excessive request (Art. 12(5)).
- Identity: Art. 12(6) allows "additional information necessary to confirm the identity" only where there are "reasonable doubts".
- UK: Art. 12(3) now reads "before the end of the applicable time period (see Article 12A)", which is one month from the relevant time, so the sentence is still right. Optional: "as articles 12(3) and 12A of the UK GDPR require". Art. 15(1A), treated as in force from 1 January 2024, limits access to what "a reasonable and proportionate search" finds; asking for "all of it" is still a fair request, so no change.

### 10. The ID reply: wrong for post and forms

The reply says "I am writing from the address I use with you, which should be enough." The EDPB backs the point: "it is disproportionate to require a copy of an identity document in the event where the data subject making a request is already authenticated by the controller" (01/2022, para. 73), and copies of ID cards "should generally not be considered an appropriate way of authentication" (para. 75). The ICO agrees: "If the requester's identity is obvious to you, you are unlikely to require more information. This particularly applies when you have an ongoing relationship with the person", and on its public page it would not expect ID "if you make a request to your employer from your work email", but would "if you send a SAR from an email address that doesn't match the one in their records".

But the sentence is only true when the request went by email from the account's address. A request by post or through a web form is not "writing from the address".

Fix: for email, keep the sentence. For post and forms, use: "The details in my request match the account I have with you, which should be enough." The rest stays.

### 11. The reminder: right

Nothing in the law shapes a reminder. It names the request, the article, and the date, and says what comes next. That holds for GDPR.

**UK: wrong since 19 June 2026.** The DUAA added section 164A to the Data Protection Act 2018: "A data subject may make a complaint to the controller", and the controller "must acknowledge receipt of the complaint within the period of 30 days beginning when the complaint is received" and then respond and tell the outcome. The ICO recommends this step first, though it is not required: "In most cases, we recommend that you raise your concern with the organisation first and give them a chance to put things right", and its complaint form asks for "a copy of the complaint you made to the organisation". Its questionnaire then says: "If you've not received a response to your complaint after one month you can complain to us."

The UK reminder is not framed as such a complaint, so the company owes it no acknowledgement, and the ICO may send the user back.

Fix, in `uk-gdpr.toml`'s `reminder`, after "Please send it now.": "Please treat this letter as a complaint under section 164A of the Data Protection Act 2018. If I do not hear from you, I will complain to the {regulator}." And for the UK only, the Follow up step turns to the complaint one month after the reminder, not 14 days (D-DR-006, D-DR-035), with a per-law `complaint_wait_days` in the rule (14 for GDPR, 30 for the UK). The user can still complain at any time, as now.

### 12. The complaint: right, with a language gap

Art. 77(1) gives every person "the right to lodge a complaint with a supervisory authority, in particular in the Member State of his or her habitual residence, place of work or place of the alleged infringement". Downlink picks the regulator from where the user lives, and in Germany from their state (D-DR-027), which is right: the state authority deals with private companies, and in Bavaria that is the BayLDA, as shipped.

Unclear: several authorities take complaints only in their own language: Poland's UODO, Bulgaria's CPDP, Lithuania's VDAI, and Hungary's NAIH say so on their pages, and Norway's form needs BankID. Downlink writes the complaint in English. The fix is not a wording change; the question is whether the complaint step should say so for those countries ("This regulator takes complaints in Polish.").

UK: Art. 77 is gone from the UK GDPR; the right is now section 165(2) of the DPA 2018: "A data subject may make a complaint to the Commission". The complaint letter cites no article for it, so nothing changes. Two things in `uk-gdpr.toml`'s regulator:

- **Wrong:** `complaint_page` redirects to a questionnaire. Fix: `https://ico.org.uk/make-a-complaint/data-protection-complaints/`, the ICO's live landing page.
- **Unclear:** legislation.gov.uk's revised texts say "the Commission" from 30 September 2026, as the DUAA replaced the Information Commissioner with the Information Commission; the ICO's own site still says "ICO". The commencing order did not load. Keep "The Information Commissioner's Office" until the ICO's own pages change, and check again before stable 0.2.0.

### 13. The regulator records: three wrong, fifteen weak links

Checked against the EDPB's members page and each authority's own site, 2026-12-06. The rest of the addresses spot-checked (Belgium, Estonia, Hamburg, Italy, Latvia, Lithuania) are current.

Wrong:

| Country | Field | Shipped | Fix | Source |
| --- | --- | --- | --- | --- |
| IE | address | 21 Fitzwilliam Square South, Dublin 2, D02 RD28 | 6 Pembroke Row\nDublin 2\nD02 X963\nIreland | [DPC, how to contact us](https://www.dataprotection.ie/en/contact/how-contact-us) |
| PL | address | ul. Stawki 2, 00-193 Warszawa | ul. Stanisława Moniuszki 1A\n00-014 Warszawa\nPoland | [EDPB members](https://www.edpb.europa.eu/about-edpb/about-edpb/members_en) (UODO moved in 2025) |
| CZ | complaint_page | https://www.uoou.cz/ | https://uoou.gov.cz/verejnost/stiznost-na-spravce-nebo-zpracovatele | [ÚOOÚ](https://uoou.gov.cz/en/) |

Weak: these link the authority's home page, where its own complaint page exists. Opened directly: Denmark, Italy, Estonia. The others came from search results and need opening once before they ship.

| Country | Complaint page |
| --- | --- |
| BG | https://cpdp.bg/en/lodging-complaints-and-alerts/ |
| DK | https://www.datatilsynet.dk/english/file-a-complaint |
| EE | https://www.aki.ee/meist/vota-uhendust/kaebus-isikuandmete-kaitse-asjas |
| GR | https://www.dpa.gr/en/individuals/complaint-to-the-hellenic-dpa |
| HU | https://naih.hu/data-protection/investigation-by-the-authority |
| IS | https://island.is/kvortun-til-personuverndar (personuvernd.is now redirects to island.is) |
| IT | https://www.garanteprivacy.it/diritti/come-agire-per-tutelare-i-tuoi-dati-personali/reclamo |
| LT | https://vdai.lrv.lt/lt/veiklos-sritys-1/skundu-nagrinejimas/ |
| LV | https://www.dvi.gov.lv/en/services/complaint-concerning-processing-personal-data |
| NO | https://www.datatilsynet.no/en/about-us/contact-us/how-to-complain-to-the-norwegian-dpa/ |
| PL | https://uodo.gov.pl/en/681/1404 |
| PT | https://www.cnpd.pt/cidadaos/participacoes/ |
| SE | https://www.imy.se/other-lang/in-english/about-us/complaints/ |
| SI | https://www.ip-rs.si/en/data-protection/how-to-file-an-application |
| DE-NW | https://www.ldi.nrw.de/beschwerde |

Thuringia has no complaint page beyond a PDF form on its home page, so its home page stays. Norway's postcode reads 0105 in the records and 0150 on the EDPB page; check before changing.

### 14. Three days for post: unclear

`post_days = 3` is not in any law; the time runs from when the request "reaches the controller" (EDPB 01/2022, para. 159), and some countries have their own rule for when a message counts as received (its footnote 90). The app marks the date as a guess and lets the user enter the real one, which is the right shape. Keep it.

## Ken's answers

Ken took every recommendation on the legal-reading page, 2026-12-06. The fixes are chunk CH-89, before stable 0.2.0.

| Item | Decision |
| --- | --- |
| 2. Weekends and holidays | D-DR-083: say it, keep the code |
| 3. The clock after an ID check | D-DR-074: GDPR pauses, the UK restarts, both from arrival |
| 4. The letter's due date for post | D-DR-075: from the guessed arrival |
| 6. Access | D-DR-076: add all three |
| 7. Erasure | D-DR-077: add the objection line |
| 10. The ID reply | D-DR-078: words by how it was sent |
| 11. The UK reminder | D-DR-079: the s.164A line, and a month before the complaint |
| 12. Complaint languages | D-DR-080: a language note per regulator |
| 2, 5, 12, 13. Data fixes | D-DR-081: all of them |
| Q-079 and Q-081 | D-DR-082: resolved |

## Q-079 and Q-081

- **Q-081** can close: both regulators count the same date next month, from the day of receipt, and move a weekend or public holiday to the next working day. D-DR-029 matches on the month and the weekend; on holidays it is one working day early, which item 2 deals with.
- **Q-079** can close once Ken has chosen the fixes; the fixes become a chunk of their own before stable 0.2.0. The law-file headers that say "Draft until the legal reading" can then lose that line.

## Not checked

- **CJEU judgments** were read only as the EDPB quotes them: the court's own pages did not load. C-154/21 (recipients) is cited from EDPB para. 117.
- **National laws** that add to the GDPR (receipt rules, ID rules, Germany's BDSG exceptions) are not read.
- **Other laws** (CCPA, PIPEDA, and the others in [data-requests.md](data-requests.md)) are not shipped, so are not read.
- Five regulators' complaint pages came from search results only (item 13).

## Sources

- [GDPR, Regulation (EU) 2016/679, EUR-Lex](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679): Art. 12, 15, 16, 17, 19, 21, 77.
- [Regulation 1182/71 on periods, dates and time limits, EUR-Lex](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31971R1182): Art. 2 and 3.
- [EDPB Guidelines 01/2022 on the right of access, version 2.1](https://www.edpb.europa.eu/our-work-tools/our-documents/guidelines/guidelines-012022-data-subject-rights-right-access_en): paras. 22, 57, 73 to 76, 117, 157 to 164.
- [EDPB members](https://www.edpb.europa.eu/about-edpb/about-edpb/members_en), and each authority's page in item 13.
- [UK GDPR Art. 12](https://www.legislation.gov.uk/eur/2016/679/article/12), [Art. 12A](https://www.legislation.gov.uk/eur/2016/679/article/12A.) and [Art. 15](https://www.legislation.gov.uk/eur/2016/679/article/15), revised text on legislation.gov.uk.
- [Data (Use and Access) Act 2025](https://www.legislation.gov.uk/ukpga/2025/18/contents): s.76, s.78, s.103, s.142; and [S.I. 2026/82](https://www.legislation.gov.uk/uksi/2026/82/made), Commencement No. 6: s.76 from 5 February 2026, s.103 from 19 June 2026.
- [DPA 2018 s.164A](https://www.legislation.gov.uk/ukpga/2018/12/section/164A) and [s.165](https://www.legislation.gov.uk/ukpga/2018/12/section/165).
- [ICO, right of access: what should we consider when responding to a request?](https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/right-of-access/what-should-we-consider-when-responding-to-a-request/) (updated 8 December 2025): counting, ID, fees, clarification.
- [ICO, how to make a data protection complaint](https://ico.org.uk/for-the-public/how-to-make-a-data-protection-complaint/) and [check if you can complain](https://ico.org.uk/make-a-complaint/data-protection-complaints/check-if-you-can-complain/).
- [ICO, what to expect after making a subject access request](https://ico.org.uk/for-the-public/getting-copies-of-your-information-subject-access-request/what-to-expect-after-making-a-subject-access-request/).
