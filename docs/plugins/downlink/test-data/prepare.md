# Downlink test data: Prepare and the hand-over

Flows: Prepare, Hand-over from Uplink. Shared rules and personas are in [core.md](core.md).

## Rules

- Service names and domains handed over from Uplink (DR-05; 2026-11-04).
- German states are ISO 3166-2 subdivision codes, such as `DE-BY`. Fixtures include all 16. (2026-11-04)
- The company list fixture is synthetic. It mixes real service names and domains with invented `.test` companies, and has an older and a newer version for the list update. It is for unit tests only. End-to-end scenarios seed the plugin's shipped company list as shipped (E2E-021, accepted 2026-11-05). (DR-03; 2026-11-04)
- The Uplink hand-over is a synthetic payload of service names and domains only. Test data never reads a real Uplink checklist. (2026-11-04)
- Uplink payload fixtures carry only name and domains. One negative fixture with extra fields proves they are dropped. (2026-11-04)
- A state's regulator comes from its shipped row. Test data never assumes which state authority covers companies. (2026-11-04)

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

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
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
| U1 | `netflix.com` against the list's `netflix.com`. Match. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U2 | `Spotify.com`, mixed case. Match. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U3 | `mail.github.com`, a subdomain of a list domain. Matches GitHub by registered domain. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U4 | `xn--bcher-kva.test` against a list entry `bücher.test`. Match. | DR-05 | unit |
| U5 | "Netflix" with `netflix.test`. No domain matches, so the name matches Netflix. Run on its own. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U6 | An empty domain list. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U7 | A duplicate inside one payload. | DR-05 | stored in `uplink-handover-received`, then the hand-over arrives |
| U8 | "Deliveroo" with `tesco.com`. The domain matches Tesco and the name matches Deliveroo. The domain wins. | DR-05 | unit |
| U9 | `mail.amazon.co.uk`, under a two-part public suffix. Matches Amazon (`amazon.co.uk`). | DR-05 | unit |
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

## Journey states

- `fresh-install`. Nothing set. This is D1.
- `residence-uncovered`. `p-out` set to CH, with one request kept by hand and no due date.
- `residence-set-no-companies`. `p-uk` set to GB, with no companies.
- `residence-germany-state`. `p-eu` set to DE and DE-BY, with no companies.
- `residence-germany-moved`. The D2 Germany step after the move to DE-BE, with one sent request made under DE-BY.
- `uplink-handover-received`. D5 payload 1 applied, with five companies asking for a contact.

## Gaps

- What happens to a company the user picked when a newer list drops it (S2) is not said.
- Which contact a service takes when its domains match two different list entries is not said. There is no fixture until it is.
- Whether search treats `ß` as `ss`, or `ø` as `o`, is not said. Neither is an accent under Unicode decomposition.
- The Uplink payload's exact shape is defined by the app hand-over, which this spec cannot read. D5 describes content only.
- When the user moves from one German state to another, DR-02 says a sent request keeps its law and due date. It does not say whether a complaint about that request (DR-13) goes to the old state's regulator or the new one. D2 asserts only the law and the due date.
- DR-02 does not say what happens when DE is picked and no state is chosen yet (W1).
- Some German companies answer to the federal regulator, not a state one, for example in telecoms or post. The stories name only state regulators, so there is no fixture for that.
- DR-03 does not give the order inside each group, so tests assert only the group order.
- DR-03 does not say what the empty search shows when my list is empty. Tests assert only that no list entry appears.
- DR-03 does not say whether a search of only spaces counts as empty.
- DR-03 does not say where an entry with no relevance data ranks (S6).
- This spec cannot see the shipped company list. Until a shipped entry with an accent, the reach warning, or no relevance data is named, accent folding, the reach warning, and S6 are unit checks only.
- DR-03 does not say whether a row shows which countries it is relevant to, so the group order and "nothing is hidden" are unit checks on the invented list.
- D5 still names companies only the invented list has. DR-05 did not change, so it waits for its next refresh.
