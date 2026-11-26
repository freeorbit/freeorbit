# Ordering services by importance

What one real mailbox's scan showed about Uplink's categories and order, measured 2026-11-26, and the score that came of it. Counts only: the services are a real person's, so no name, domain, or address is kept here. The agreed parts are in [the Uplink decisions](../log/decisions/uplink.md).

## How it was measured

One run over a copy of Ken's own Uplink database, with his yes for that run, by a scratch script that was not kept.

- **What it read.** The scan's rows only: message count, first and last day, kinds, domains, and addresses. The scan keeps no subjects or bodies.
- **What it did.** It replayed today's placement (catalog, then the kind rule) and simulated the changes below against the same rows.
- **The catalog.** It held 14 services at the time.

## What the checklist held

624 services were on the checklist, from 739 the scan found.

| Measure | Services |
| --- | --- |
| Unsorted | 392 (63%) |
| Newsletters | 185 |
| Shopping, Finance, Subscriptions, Social, Work | 31, 11, 2, 2, 1 |
| No mail in over five years | 219 (35%) |
| Last mail within a year | 211 |
| One or two messages | 225 |
| Same name under two organization keys | 19 groups |

## Why services were Unsorted

Most Unsorted services had no kind that maps to a category, not two kinds that disagree.

| Cause | Services |
| --- | --- |
| Only kind is "you wrote to them" | 181 |
| No kind at all | 122 |
| Only account kinds: sign-up, welcome, verify, or security | 54 |
| Two mapping kinds that disagree | 30 |
| Other mixes | 5 |

- **The 30 conflicts held the biggest banks.** A statement and one list-header mail make Finance and Newsletters, so the service fell to Unsorted.
- **Mail count put the wrong service first.** Unsorted was led by a sender with over a thousand messages and no mail since 2016.

## What the changes did

Each change was simulated on the same rows.

| Change | Effect |
| --- | --- |
| A kind priority: statement or invoice, then subscription, then a purchase kind, then list headers | Finance 11 to 24; every bank in a conflict moved to Finance |
| Government domain endings such as `.gov`, `.gov.au`, `.gov.uk` | 12 to Government, all correct by eye |
| Both together | Unsorted 392 to 350 |

- **Wrong placements remained.** A cloud provider's invoices made it Finance, and a health fund's receipts made it Shopping.
- **Categories stay patchy without more knowledge.** The rest needs the catalog to grow or a model to name the organization.

## The importance score

A score from the scan's own facts put the right services first, where the category did not.

| Signal | Points |
| --- | --- |
| An account kind: sign-up, welcome, verify, or security | +3 |
| A bill kind: statement or invoice | +3 |
| A purchase kind: receipt, order, shipping, or subscription, with no bill kind | +2 |
| I wrote to them | +2 |
| Last mail within a year, or else within three years | +2, or +1 |
| No mail in over five years | −3 |
| First to last mail spans two years or more | +1 |
| List headers are the only kind | −3 |
| Message count | a tie-break only |

- **What came first.** Banks, the pension fund, the rent agent, the internet provider, and the health fund led Unsorted.
- **What sank.** The dormant thousand-message sender fell below every active account.

## Mail I wrote

The 182 services whose only kind was "you wrote to them" mix people at companies with customer service.

| Addresses seen | Services |
| --- | --- |
| Only names of people, such as `jane.doe@` | 129 |
| Only team addresses, such as `support@` or `claims@` | 15 |
| Both | 14 |
| Neither pattern | 24 |

- **One address, few messages.** 126 had one address, and 99 had two messages.
- **Addresses do not settle it.** A claims handler writes from a person's address too, so what the organization is decides it.

## Same-name rows

Matching duplicates by name alone would merge different government services.

| Rule | Groups |
| --- | --- |
| Same name | 19 |
| Same domain label under a different suffix, such as `.com` and `.co.in` | 18 |
| Both name and label | 16 |
| Same name, different label: a wrong merge | 3 |
