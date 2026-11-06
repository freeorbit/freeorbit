# Downlink test data: Ask

Flows: Ask. Shared rules and personas are in [core.md](core.md).

## Rules

- Correction content: what is wrong about the user and what it should say. In use, this can be sensitive. (2026-11-04)
- The clipboard is a fake that records what was copied. A test never reads or writes the real clipboard. (2026-11-04)

## Datasets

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

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| N1 | Name variants: Greek, Irish fada, Polish, Arabic right-to-left, combining marks (`e` plus U+0301). | DR-07, DR-16 | typed at `companies-picked`, then the name field of the letter |
| L1 | A letter edited to 20,000 characters. The `mailto:` passes about 2,000 characters. | DR-07, DR-08 | typed at `letter-drafted-unsent`, then edit the letter and Send it yourself |
| L2 | A letter with emoji, right-to-left text, and CRLF and LF mixed. | DR-07, DR-08, DR-16 | typed at `letter-drafted-unsent`, then edit the letter and Send it yourself |
| L3 | A letter that is short in characters but, being mostly Greek and Polish, is about 2,000 characters long once percent-encoded. | DR-08, Gaps | typed at `letter-drafted-unsent`, then edit the letter and Send it yourself |

## Journey states

- `letter-drafted-unsent`. The Bright Kettle access letter filled in, not marked sent.

## Gaps

- The length that counts as too long for a mail draft is not given, nor whether it is measured before or after encoding (L3). D7 asserts only that a draft is never cut short.
