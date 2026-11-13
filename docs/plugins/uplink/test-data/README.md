# Uplink test data

Written blind from the overview, stories, flows, and [the rules](core.md) on 2026-10-28. Process: [test-data-process.md](../../../workflow/test-data-process.md).

Updated: 2026-11-13

Status: accepted by Ken on 2026-11-02. Last refreshed 2026-11-09, for the journey states the frames show. Each refresh is under [Refresh history](#refresh-history).

## Inputs

The main input is a Google Takeout archive the user downloads. It holds mail as mbox with Gmail labels, contacts as vCard, and calendars as iCal. The power-user variant reads the same mailbox through read-only IMAP with an app password.

Some stories still say "connect Gmail". In this spec, "connect" means "load a Takeout archive", or "connect by IMAP" for the variant. Each dataset says which door it uses.

## Areas

Each area file holds its own rules, datasets, fixtures, journey states, and gaps. The rules and spec every area shares are in [core.md](core.md), and the format rules in [formats.md](formats.md). A story's files are the ones that name it, in a `Covers` line, a rule tag, or a row.

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [assess.md](assess.md) | Assess, Advanced options (the IMAP door) | D01, D02, D03, D14 | GM-01, GM-02, GM-07, GM-08, GM-09, GM-10, GM-13, GM-19, GM-26 |
| [assistant.md](assistant.md) | Optional assistant | D16 | GM-05, GM-27, GM-28, GM-29, GM-30, GM-31 |
| [catalog.md](catalog.md) | Discover and categorize | D04, D17, D18 | GM-02, GM-13, GM-14, GM-15, GM-18, GM-21, GM-28, GM-32 |
| [checklist.md](checklist.md) | Guided account updates (the checklist, its export, and Send to Downlink) | D19, D21, D10 | GM-16, GM-17, GM-18, GM-26, GM-27, GM-31, GM-32, GM-33, GM-34 |
| [contacts.md](contacts.md) | Notify contacts | D11 | GM-19, GM-20, GM-30 |
| [forwarding.md](forwarding.md) | Forwarding and filters, Monitor stragglers | D05, D09 | GM-07, GM-11, GM-12, GM-21 |
| [guides-tab/](guides-tab/README.md) | Find guides in bulk | D22 | GM-16, GM-31, GM-34, GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41 |
| [guides.md](guides.md) | Guided account updates (the service guides and their tasks) | D20 | APP-24, GM-16, GM-18, GM-27, GM-31, GM-32, GM-34 |
| [move.md](move.md) | Move mail, contacts, and calendar | D06, D07, D08 | GM-07, GM-08, GM-09, GM-10, GM-12, GM-13, GM-19 |
| [provider.md](provider.md) | Choose a provider, Set up the new account | D12, D13 | GM-03, GM-04, GM-06, GM-24 |
| [retire.md](retire.md) | Retire Gmail | D15 | GM-22, GM-23 |
<!-- /areas -->

## Datasets

Each generated dataset comes with a ground-truth manifest. The manifest holds:

- the expected counts for messages, threads, labels, contacts, calendars, and events;
- the expected services, each with a category and the kinds of mail that match;
- the expected filters and labels.

The generator writes the manifest from the seed. Passing runs compare against it.

## Rules by category

Piloted on 2026-11-13: the rules from the 2026-11-13 refresh, in one table by category, accepted by Ken the same day. The full wording is in each file's `## Rules`, and fixtures and checks cite these IDs. Older rules are not yet in this table.

| ID | Category | File | Rule, in short | Stories |
| --- | --- | --- | --- | --- |
| R-01 | Stand-ins | core | One local Claude stub plays the Messages API and its web tools from fixed text, records every request, and reaches no network | GM-29, GM-37 |
| R-02 | Stand-ins | core | The Claude keys are the fake strings `…-301` and, for the wrong key, `…-302` | GM-29, GM-37 |
| R-03 | Stand-ins | core | No real key or real API, and no test spends money | GM-29, GM-37 |
| R-04 | Never sent | core | The Claude stub gets no canary, address, own-guide marker, flag reason, or unsubscribe link; the key only in its auth header | GM-16, GM-29, GM-37, GM-39 |
| R-05 | Never sent | guides | The no-own-guide-marker rule covers the Claude stub | GM-16, GM-31 |
| R-06 | Never sent | guides-tab | A run's request holds the name, seen domains, and task names, plus the sections and reason for a check, and nothing else | GM-37, GM-39 |
| R-07 | Never sent | guides-tab | A flag reason holds `DLPH-FLAG-<n>` and reaches no stub, export, or catalog file | GM-39, GM-41 |
| R-08 | Never sent | assistant | A typed question offers Claude no web tool | GM-29 |
| R-09 | Money and limits | guides-tab | Estimates, spend, and the cap are asserted only by how they relate, never by a price | GM-36, GM-37 |
| R-10 | Trust | guides-tab | A service's domains are its seen domains under their registrable domains; an unseen catalog domain is not sent | GM-37 |
| R-11 | Trust | assistant | On the Claude path, a source counts as read only when the stub recorded fetching it | GM-29 |
| R-12 | Trust | assistant | Claude-path tests keep the tool stub connected, so a stray call to it shows | GM-29 |
| R-13 | Time | guides-tab | Stale is more than 12 months before the fixed today; the same day is not asserted | GM-39 |
| R-14 | Time | guides-tab | Each state names its fixed today and each run's date; nothing reads the clock | GM-37 to GM-40 |
| R-15 | Data markers | guides-tab | Found guides use `DLPH-FOUND-`, `-LINK-`, and `-SOURCE-` from 201, apart from D16's 101-up | GM-38 |
| R-16 | Data markers | guides | A found guide on a D20 service is checked in D22; D20 holds none | GM-16, GM-38 |
| R-17 | Shipping | guides-tab | Add to shipped catalog writes only to a temporary copy under `target/tmp` | GM-41 |
| R-18 | Shipping | guides-tab | The shipped catalog check finds no `.test` service and no `DLPH-` marker | GM-41 |

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- **2026-11-13.** The Guides tab and Claude. New guides-tab/ folder with D22, one short file per part and topic; D16 gains the Claude path; core.md gains the Claude stub's sources. Rules proposed, waiting for Ken. GM-16, GM-29, GM-35 to GM-41.
- **2026-11-09.** Seven journey states the frames show and no scenario held: an own guide updated with an added task, an own note, a provider picked, two Move steps, and two Overview states, with four rules. Chunk 35e (GM-02 to GM-04, GM-07 to GM-13, GM-16, GM-31).

- **2026-11-07, later.** For GM-15 and GM-16. Ken accepted its 11 proposed rules.
  - The order by mail inside a category in D04, D17, D18, and D19, with step 5 of the export script reversed.
  - D20's guides follow the category rules, with one-line Other emails and no Delete guide.
  - 8 `unsub-` fixtures for the unsubscribe link from the user's mail, kept out of the export and the hand-over.
- **2026-11-07.** D10, D16, D19, D20, their fixtures, two journey states, and the gaps, for task tabs and the suggested task (GM-16, GM-27, GM-29, GM-31, GM-34). Ken accepted its proposed rules.
- **2026-11-06.** D02, D17, and the scan fixtures, for the changed GM-01 and GM-13. D21 was added for GM-33. Ken accepted its proposed rules.
  - The advanced-mode halves were removed (E2E-048), and D19's and D20's guide lines moved to unit tests on their own catalog (E2E-049).
  - D09's Monitor states moved to a readable provider (E2E-050), and a contact with two emails uses the preferred one (E2E-051).
- **2026-11-05.** GM-24 and GM-26. Every dataset gained its `Starts from:` line, and every fixture its Reach.
- **2026-11-03.** `gmail-advanced-mbox-import` was dropped, since a bare mbox is not a separate door. Later, D16, its fixtures, two journey states, and the gaps, for the changed GM-29. Ken accepted its proposed rules.
- **2026-11-02.** The folder list, the address gap, and Compare two were brought in line with what had been decided.
- **2026-11-01.** D16, its fixtures, a journey state, and the gaps, twice, for the changed GM-29. Ken accepted the proposed rules of each.
- **2026-10-30.** D11, its fixtures, a journey state, and the gaps, for the changed GM-20.
- **2026-10-29.** Four refreshes:
  - The guide lines in D10, D16, and D19, for sections and a pasted note. Ken accepted its proposed rules.
  - D10, D18, D19, the add fixtures, the checklist states, and the gaps, for the changed GM-18, GM-27, and GM-32.
  - D19, the export state, and the guide fixtures, with D20 added, for the changed APP-24, GM-16, GM-27, and GM-31.
  - D13, the address fixtures, `gmail-setup-paused`, and the address gap, for the changed GM-06 and GM-24.
- **2026-10-28.** The first draft, and three refreshes:
  - After the rules were reviewed.
  - D12, D13, D16, and their fixtures, states, and gaps, for the revised GM-03, GM-04, GM-05, and GM-24.
  - D17, D18, and D19, and the GM-13 lines of D04, D10, and D16, for the accepted GM-13, GM-27, GM-28, and GM-32. A separate categorization mailbox was drafted and left out: it would replace D17, which chunk 9 already builds.
