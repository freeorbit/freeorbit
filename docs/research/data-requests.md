# Data requests research

The shape of a data requests plugin, researched 2026-11-03 for its Step 1. Nothing here is decided. The laws and the tools are a snapshot from that day, mostly from secondary sources. Check the law texts and the regulators' own guidance before anything ships.

## The rights

| Law | Who | Rights that matter here | Deadline |
| --- | --- | --- | --- |
| GDPR (EU, EEA) and UK GDPR | Anyone whose data a company in scope holds | Access (Art. 15), erasure (Art. 17), correction, objection to marketing, portability | One month from receipt. Up to two more months for a complex or numerous request, if the company says so and why within the first month. |
| CCPA / CPRA (California) | California residents | Know, delete, correct, opt out of sale or sharing | Confirm receipt within 10 business days. Answer within 45 days, plus 45 more with notice. |
| Other US state laws (about 19 or 20 states by 2026) | Residents of that state | Access and deletion in all of them | Most say 45 days plus 45. Sources disagree on a few states. |

### Other countries, for later passes

Ken chose GDPR and UK GDPR for the first pass (2026-11-03). These are the larger laws after it. The Canada row comes from the regulator's own pages. The others come mostly from law-firm and vendor summaries that disagree, so each needs the law text before it ships.

| Country | Law | Access | Erasure | Deadline | Where to complain | Confidence |
| --- | --- | --- | --- | --- | --- | --- |
| Canada | PIPEDA (Quebec has its own Law 25) | Yes | No general right. Correction, and withdrawing consent. | 30 days, plus up to 30 more if the company says so, and why, within the first 30 | Office of the Privacy Commissioner | High: the OPC's own guidance |
| Brazil | LGPD, Art. 18 and 19 | Yes. A short answer at once, or a full one | Yes, for data handled on consent or handled unlawfully | 15 days for the full answer, with no extension in the law. One guide says 30 for small companies. | ANPD, only after a formal request to the company, with proof of it | Medium |
| India | DPDP Act 2023 and DPDP Rules 2025 | A summary of the data | Yes, and correction | At most 90 days, under the final Rules | The company's grievance officer first, then the Data Protection Board | Medium. Most duties start on a staggered date, about 18 months after the Rules (November 2025). Confirm the date from the Gazette. |
| Australia | Privacy Act 1988, APP 12 and 13 | Yes | No general right yet. Correction only. Tranche 2 reforms (draft, August 2026) may add one. | "A reasonable period", which the regulator treats as 30 days | OAIC, after a complaint to the company | Medium |
| Japan | APPI | Yes, disclosure | Stop using or delete, in limited cases | "Without delay". No fixed day count found. | Personal Information Protection Commission | Low |
| South Korea | PIPA | Yes | Yes | 10 days in most sources, 30 in one | PIPC, and a dispute mediation committee | Low |
| Switzerland | nFADP | Yes | Yes | 30 days | FDPIC | Not yet checked: from memory |

What this means for the shape:

- **The deadline is a rule per law, not one number.** One month, 30, 15, 45, 90, or "reasonable". Some count from receipt, some pause for an ID check, some allow one extension with notice.
- **The rights differ.** Erasure is missing in Canada and Australia. A letter that asks for it there asks for nothing the law gives.
- **The next step after silence differs.** Brazil and Australia want a formal request to the company first, and India a grievance officer, before the regulator.
- So each law can be one data row: the rights, the deadline rule, the extension rule, and the complaint route. A new country is another row, as a new provider is in Uplink.

Points that shape the journey:

- **Identity checks pause the clock.** Under the UK ICO's guidance, a company that needs proof of identity asks for it promptly, and the month starts when the proof arrives. A request for clarification alone does not pause it.
- **The day of receipt counts.** The ICO now counts the day the request arrives as day one.
- **A silent company has a next step.** A reminder, then a complaint to the regulator (a data protection authority in Europe, the ICO in the UK, the CPPA or the state attorney general in the US).
- **Where the law applies is the user's question, not the app's.** It depends on where the user lives and where the company operates. The app can explain it. It should not decide it.

## Existing tools

- **datarequests.org (Datenanfragen.de e.V., Germany).** A non-profit. Its request generator runs in the browser, so the data stays on the user's machine. It writes requests, reminders ("admonitions"), and complaints. Its company database, with privacy contact addresses, is kept in a public repository ([datenanfragen/data](https://github.com/datenanfragen/data)), and the site's code is MIT. It covers GDPR only and removes companies the GDPR does not apply to.
- **YourDigitalRights.org (Conscious Digital, a non-profit).** Says it covers 25 or more laws and 41,000 or more companies, tracks follow-ups, and escalates to regulators. It says its code and data are open. It is a website, and the request is sent through it.
- **Commercial services** (Mine, Saypurple, and others) find companies from the user's inbox and send requests for them. That is the automated shape the vision does not take by default.

None of these is a desktop app that keeps the whole journey on the machine: which companies, which request, when it went, when it is due, what came back, and what to do next.

## The gap

The letter is the easy part, and free generators already write it. What the user loses is the tracking: the date it went, the date it is due, a pause for an ID check, a reply that is incomplete, a reminder, and a complaint. That is a long, pausable journey with a status per company, which is what the app shell is for.

## Questions this raises for Step 1

- Where does the list of companies come from: the Uplink checklist, a shipped catalog (perhaps built from datarequests.org's open data, if its license allows), the user's own entry, or all three?
- Which laws are in the first pass: GDPR and UK GDPR only, or the US states too?
- How is a request sent: the user copies the letter into their own mail or a web form, the app opens a draft in their mail client, or the app sends it from the connected mailbox?
- How far does the plugin go after the deadline: a reminder, a complaint letter, or only an explanation?
- What the plugin keeps of the replies: a note and a date, the files the company sent, or a look through the files.

## Sources

- [datarequests.org, its generator and open source](https://www.datarequests.org/generator)
- [datarequests.org open source page](https://datarequests.org/open-source)
- [YourDigitalRights.org about page](https://yourdigitalrights.org/about)
- [ICO training module on the rights of the individual](https://ICO.ORG.UK/media/for-organisations/training/4022206/module-8-the-rights-of-the-individual-part-1.pdf)
- [Fieldfisher on the ICO's change to the SAR deadline](https://www.fieldfisher.com/en/services/privacy-security-and-information/privacy-security-and-information-law-blog/whatadifferenceadaymakes)
- [IAPP on US state privacy requirements as 2026 begins](https://iapp.org/news/a/new-year-new-rules-us-state-privacy-requirements-coming-online-as-2026-begins)
- [Offlist on 2026 US state privacy rights](https://www.offlist.me/blog/2026-us-state-privacy-laws-data-broker-rights)
- [OPC: PIPEDA principle 9, individual access](https://www.priv.gc.ca/en/privacy-topics/privacy-laws-in-canada/the-personal-information-protection-and-electronic-documents-act-pipeda/p_principle/principles/p_access/)
- [PIB: the DPDP Rules 2025](https://static.pib.gov.in/WriteReadData/specificdocs/documents/2025/nov/doc20251117695301.pdf)
- [KPMG guidance on the DPDP Rules 2025](https://assets.kpmg.com/content/dam/kpmgsites/in/pdf/2025/11/dpdp-rules-2025-guidance-to-dpdp-act-implementation.pdf)
- [Spruson on the tranche 2 Privacy Act reforms](https://www.spruson.com/proposed-tranche-2-privacy-act-reforms-australia/)
- [Sprintlaw on the right to be forgotten in Australia](https://sprintlaw.com.au/articles/right-to-be-forgotten-essential-guide-for-australian-businesses/)
- [Littler on the ANPD complaint system](https://www.littler.com/news-analysis/asap/brazilian-data-protection-authority-anpd-updates-system-filing-complaints)
- [Presencis on LGPD Article 19](https://cdn.presencis.com/regulations/lgpd/article-19/)
- [VeraSafe on Korean PIPA](https://verasafe.com/blog/understanding-korean-pipa-a-guide-for-foreign-businesses)
- [TrustArc on Japan's APPI](https://trustarc.com/regulations/japan-appi/)
