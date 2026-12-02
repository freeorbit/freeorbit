# Guide coverage before going public

Why Uplink's guides look empty, which services and countries to cover first, how to author guides safely, and the UI options against the empty feel. Researched 2026-12-02. Ken's decisions are D-GM-227 to D-GM-230 in [the Uplink decisions](../log/decisions/uplink.md), and the work is CH-79 and CH-80 in [the build order](../log/build-order.md).

## What is there today

- **Where guides live.** `plugins/uplink/data/services/*.toml`, one file per service, found by `plugins/uplink/backend/build.rs`. Each file holds a name, domains, one category, sources, a checked date, the Change email sections, and optional `[[task]]` tables for Other emails, Unsubscribe, and Delete account.
- **What ships.** 14 files. 10 have Change email steps, and 3 of those (Chase, Facebook, GitHub) have the other tasks too. Amazon, LinkedIn, and Kaiser are name-only stubs, and Daily Stoic is a newsletter with no guide. Netflix has one thin step that links the help centre's front page. Amazon matches only `amazon.com`.
- **Categories** are fixed: Finance, Government, Health, Subscriptions, Social, Work, Shopping, Newsletters, Unsorted. Shipped: Finance 3, Subscriptions 3, Shopping 2, Social 2, and 1 each for Government, Health, Newsletters, and Work.
- **Countries** are not modelled in Uplink. The checklist is built from the user's own mail, so it is already local. Country matters for which guides we write and which domains a file lists, such as `amazon.de`. Downlink does model country: `countries.toml` holds 249 ISO codes, but only `gdpr` and `uk-gdpr` have law files, and `companies.toml` holds 2,679 companies imported from datarequests.org (CC0) with `countries` tags.
- **Why it feels empty.** One real mailbox gave 624 checklist services against a 14-file catalog (`docs/research/service-importance.md`): 392 Unsorted, 185 Newsletters, 31 Shopping, 11 Finance, and 2, 2, and 1 in Subscriptions, Social, and Work. Newsletters and Shopping already get the Unsubscribe link from the user's own mail (GM-16). The "no guide" feel comes from the roughly 50 key rows (Finance, Government, Health, Subscriptions, Social, Work, and Shopping accounts) and the "38 to find" or "N have no guide" counts (GM-35). With AI off there is no Guides tab, and each of those rows says "no guide".
- **Frames.** `docs/design/frames/uplink/guides/` holds 18 frames: Find new, confirm, run, done, cap, refused, check, review, edit, discard, no-Claude, the Ship views, and Placeholders for find-none, review-none, and shiplist-none. `accounts/gm-accounts-no-guide.html` shows a service with no guide, where the user wrote a note. No frame shows a category fallback or coverage framing.
- **The authoring path already exists.** Find new (Claude web, checks for https links on the service's domains and for sources Claude fetched), then Review, then Mark checked, then the dev-only Ship many (GM-41), which writes the TOML files. Check existing re-checks guides older than 12 months, or flagged ones. The one gap is getting target services onto a checklist without a real mailbox: one added by name has no domains, so Find leaves it out.

## 1. Categories and services first, ranked by reach

The rank weighs how likely a service is in a Gmail user's inbox against how much it hurts to miss the email change. Accounts where Gmail is the sign-in or the security address come first. This is a judgement from global popularity. Confirm it at chunk start against Cloudflare Radar's per-country top 100, which is CC BY-NC: fine to read for picking, not to ship.

| Wave 1, global (about 40) | Services |
| --- | --- |
| Finish what ships | Amazon (steps, plus the regional domains: .co.uk, .de, .ca, .com.au, .in, .fr, .it, .es, .co.jp), LinkedIn, Netflix (real steps), Kaiser (steps, or drop it) |
| Account hubs (Unsorted or Work) | Apple Account, Microsoft account, Dropbox, Adobe, Zoom |
| Social | Instagram, X, TikTok, Reddit, Discord, Pinterest, Snapchat |
| Subscriptions | Disney+, Amazon Prime Video (the Amazon file), Audible, Max, Hulu, YouTube Premium (points to the Google account), Duolingo, Patreon, Steam, PlayStation Network, Xbox (the Microsoft file), Epic Games |
| Finance | Revolut, Klarna, Venmo, Cash App, Coinbase, American Express, Stripe (for sellers) |
| Shopping | eBay, AliExpress, Temu, Shein, Walmart, IKEA, Uber and Uber Eats, Airbnb, Booking.com, Expedia, DoorDash |
| Work | Slack, Notion, Atlassian, Indeed, Upwork, Fiverr |

## 2. Shortlist by country

Wave 2 covers the four English-speaking markets. Wave 3 adds the larger non-English ones. Banks and government come first, because they matter most and are least likely to be found by Find new.

| Country | Uplink services | Downlink law |
| --- | --- | --- |
| US | Bank of America, Wells Fargo, Capital One, Citi, Discover; SSA (my Social Security), USPS Informed Delivery; MyChart (one guide, since every provider runs its own); Verizon, AT&T, T-Mobile, Xfinity; Target, Costco, Best Buy | CCPA/CPRA (California), later |
| UK | Barclays, HSBC UK, Lloyds, NatWest, Nationwide, Monzo, Starling; GOV.UK One Login, HMRC, DVLA; NHS App; BT, Sky, EE, Vodafone, Virgin Media; Tesco, Argos, Royal Mail, Deliveroo | UK GDPR, shipped |
| Australia | CommBank, Westpac, ANZ, NAB, ING AU; myGov, ATO, Medicare (via myGov); Medibank, Bupa; Telstra, Optus; Australia Post, Woolworths, Coles; AGL, Origin | Privacy Act APP 12 (medium confidence), later |
| Canada | RBC, TD, Scotiabank, BMO, CIBC, Interac; CRA My Account, My Service Canada; Rogers, Bell, Telus; Canada Post | PIPEDA (high confidence, regulator's own pages): the first new law |
| Germany | Sparkasse (one general guide), Deutsche Bank, Commerzbank, ING DE, DKB, N26; ELSTER, Deutsche Rentenversicherung; TK, AOK; Telekom, Vodafone DE, O2; Otto, Zalando, DHL, Deutsche Bahn; GMX, WEB.DE | GDPR, shipped |
| France | BNP Paribas, Crédit Agricole, Société Générale, Boursorama; impots.gouv, Ameli, CAF, FranceConnect; Doctolib; Orange, SFR, Free, Bouygues; La Poste, SNCF Connect, Leboncoin, Fnac | GDPR, shipped |
| Netherlands | ING NL, Rabobank, ABN AMRO; DigiD, Belastingdienst; KPN; bol.com, PostNL, Thuisbezorgd | GDPR, shipped |
| India | SBI, HDFC, ICICI, Paytm, PhonePe; Income Tax e-filing, DigiLocker; Jio, Airtel; Flipkart, Swiggy, Zomato, IRCTC | DPDP (most duties start in about May 2027), later |
| Brazil | Nubank, Itaú, Bradesco, Banco do Brasil; gov.br, Receita Federal; Mercado Livre, iFood | LGPD (medium confidence), later |

The steps for non-English services stay in English. A label the user clicks is quoted as the service shows it, such as "Mon profil" or "Persönliche Daten".

## 3. Cheap and safe to author and keep current

- **Target list.** Keep one reviewed file of name, domains, category, country, and wave, such as `docs/plugins/uplink/catalog-targets.md`. Holding facts, not data, it carries no personal data.
- **Authoring scenario (recommended).** Add a synthetic `tools/testdata` scenario whose mbox holds one made-up mail from each target's domain. Then run scan, Find new, Review, Mark checked, and Ship many, all through code that already exists. That is about $0.06 to $0.12 a service, so roughly $5 for wave 1. The domains and names are public services, not people, so this keeps the test-data rule.
- **Template.** Use the existing file shape. Each file gets Change email for every category but Newsletters, and Other emails for Finance, Government, Health, Work, Social, and Subscriptions. When the pages do not cover a task, it gets `covered = false` and a `help` link.
- **Sourcing.** Use only the service's own help pages, which the existing domain and fetched-source checks already enforce. Do not import 2fa.directory (it needs attribution to redistribute) or JustDeleteMe (MIT, Delete account links only). Use them as checklists for picking targets, not as shipped data.
- **Review.** You check each guide in Review before Ship, and batch by category. At about 1 to 2 minutes a guide, wave 1 is about an hour.
- **Keeping it current.** Run Check existing over the catalog before each release, and treat a guide older than 12 months as due, as today. Add a release-checklist line: "catalog check run; flagged guides fixed or removed".

**What a guide must not do or claim:**

- Say the change is done, complete, or safe.
- Give phone numbers, support email addresses, or chat links, since those can be spoofed.
- Ask for or mention ID numbers, passwords, or codes.
- State the user's legal rights. That is Downlink's job, from law rows.
- Name prices, fees, or time limits.
- Imply a partnership. Names are used to identify the service only, with no logos.
- Copy help-page prose. Steps are short and in our own words, under the CC BY-SA 4.0 that launch-prep chose for guides.
- Link anywhere off the service's domains, or to anything that is not https.
- Speak for an app version or region it did not check. Say "In the app" or "On the website", and name the region when the steps differ.

## 4. UI options against the empty feel

| Option | What it does | Cost | Recommendation |
| --- | --- | --- | --- |
| A. Count what matters | The nudge and the "to find" count cover only key categories, and the progress line leads with coverage, such as "Guides for 9 of your 14 key services". Unsorted and Newsletters no longer swell the gap. | Small: GM-35 copy and count, 2 to 3 frames | Before launch |
| B. Category tips | A service with no guide still says so, then shows "Where most banks keep this", a short tip for its category labelled as general, with an Open button to the domain the scan saw. Eight tips, one per category. | Small to medium: a GM-16 story change, a frame, and 8 short texts | Before launch if A fits; otherwise next |
| C. Unsubscribe counts as covered | Newsletters and Shopping rows that have an unsubscribe link do not show as "no guide" in icons or counts. | Small | With A |
| D. A web search button on the no-guide state | Opens the user's browser with "&lt;service&gt; change email address". Works with AI off. | Small, but the service name goes to the user's search engine, so it needs your privacy yes | Optional |
| E. A country filter or a browse-all-guides page | Not needed: the checklist is already the user's own services. It would only make sense with a public guide index, such as the website or Q-076. | Medium | No, not before launch |

## 5. How it fits the four steps and CH-53

- **CH-79, Guide coverage wave 1 (content).** The target list, the authoring scenario (test-data process), about 40 global guides plus the finished stubs, and the release-checklist line. There are no story changes. GM-16 and GM-41 already cover the path. Do it before CH-53.
- **CH-80, The no-guide state (UI).** Options A and C, and B if wanted. It changes GM-16 and GM-35 (Step 1), then the frames (Step 2), then the build. Do it before CH-53 if you want the empty feel gone at launch.
- **After launch.** Waves 2 and 3 by country, one PR per wave. Downlink's PIPEDA row first, then CCPA. Q-076, the community catalog, stays open.
- **Measure first (optional, needs a fresh yes).** Count your own DB's key rows with and without a guide, before and after wave 1, giving counts only, as in service-importance.md. Without it, "less empty" is a guess.

## What was decided

- **D-GM-228.** CH-79 ships wave 1 and finishes the stubs. CH-80 counts only key categories and leads with coverage (options A and C). Option B, the category tips, waits until after launch.
- **D-GM-229.** Guides are authored through a synthetic scenario, then Find new, Review, and Ship many.
- **D-GM-230.** The country waves after the global one are US, UK, Australia, Canada, Germany, and France.
- **D-GM-227.** `plugins/uplink/data/catalog-state.toml`, unused since D-GM-076, is deleted in CH-79, and git history is left alone.

## Sources

- [2FA Directory API](https://2fa.directory/api): entries carry ISO 3166-1 `regions` and categories. Redistributing the data needs attribution.
- [JustDeleteMe](https://maxintel.org/licenses/justdeleteme-LICENSE.txt): MIT. Its `sites.json` holds delete-account links and notes.
- [Cloudflare Radar about page](https://radar.cloudflare.com/about) and [domain ranking datasets](https://developers.cloudflare.com/radar/investigate/domain-ranking-datasets/): a top 100 for each country, refreshed daily. The data is CC BY-NC 4.0.
- [Tranco](https://tranco-list.eu/): a research top-sites list. Its licence was not confirmed.
- [service-importance.md](service-importance.md): the one-mailbox counts behind the empty feel.
- [data-requests.md](data-requests.md#other-countries-for-later-passes): the other countries' laws, for Downlink.

## Wave 2, 2026-12-03 (CH-81)

Hand-written by agents from each service's own help pages (D-GM-231), then a test that every link and source is https on its service's site and no domain is a public suffix, a check that each address opens, a cross-check of every guide against its pages, and Ken's spot check of 21. The catalog went from 32 guides with steps to 90.

Skipped, with why, for a later wave. A browser, rather than a script, may reach the blocked ones.

| Why | Services |
| --- | --- |
| Help pages refuse scripts (403, 429, 503, bot check) | Amazon, Discord, Epic Games, Revolut, Upwork, Fiverr, Walmart, Expedia, Social Security, T-Mobile, Tesco, Argos, ATO, Medibank, Optus, Woolworths, AGL, Telus, Ameli, SFR, Fnac, BNP Paribas |
| Pages drawn by script, or a login wall | Instagram, TikTok, Hulu, Audible, Temu, Best Buy, Bouygues Telecom, Telekom, Zalando, AOK, ING Deutschland, BMO, Lloyds |
| No email steps on the service's own pages | Citi, Discover, USPS, HMRC, DVLA, Nationwide, BT, Sky, EE, Deliveroo, Royal Mail, Australia Post, Coles, Origin Energy, ING Australia, TD, Canada Post, Canadian Tire, PC Optimum, ELSTER, Deutsche Rentenversicherung, Sparkasse, Crédit Agricole, Doctolib, SNCF Connect, France Travail, AliExpress, Booking.com, Medicare |
| Personal steps not found | American Express |
| A shared government domain | CRA and My Service Canada (both on canada.ca, which would name every Canadian government sender) |
