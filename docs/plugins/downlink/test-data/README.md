# Downlink test data

Written blind from the overview, stories, flows, and the rules in [core.md](core.md) and [formats.md](formats.md). Redrawn in chunk 38f as one folder per flow area, on top of [shared/](shared/README.md). Process: [test-data-process.md](../../../workflow/test-data-process.md).

Updated: 2026-12-09

Status: drawn fresh in 38f; DS-DR-17 to DS-DR-32 are built, and 38f2 retired the old DS-DR-1 to DS-DR-16.

## Areas

Each folder holds one flow area's rules, datasets, states, topic files with input classes and edge cases, and gaps. The rules every area shares are in [core.md](core.md) and [formats.md](formats.md), and the shared spec in [shared/](shared/README.md).

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [ask.md](ask.md) | Ask | DS-DR-23 | DR-02, DR-06, DR-07, DR-08, DR-10 |
| [follow-up.md](follow-up.md) | Follow up | DS-DR-28 | DR-02, DR-12, DR-13, DR-14, DR-15 |
| [hand-over.md](hand-over.md) | Hand-over from Uplink | DS-DR-22 | APP-37, DR-05, DR-17, GM-33 |
| [optional-ai/](optional-ai/README.md) | Optional AI | DS-DR-32 | DR-18, DR-19, DR-20 |
| [overview.md](overview.md) | Overview | DS-DR-17 | DR-01, DR-02 |
| [prepare.md](prepare.md) | Prepare | DS-DR-19 | DR-02, DR-03, DR-04, DR-07, DR-08, DR-17 |
| [records.md](records.md) | Records | DS-DR-30 | DR-10, DR-16, DR-17 |
| [shared/](shared/README.md) | none of its own; every flow area starts from it | none | DR-01, DR-02, DR-03, DR-04, DR-05, DR-06, DR-07, DR-08, DR-09, DR-10, DR-11, DR-12, DR-13, DR-14, DR-15, DR-16, DR-17, DR-18, DR-19, DR-20 |
| [wait.md](wait.md) | Wait | DS-DR-25 | DR-09, DR-10, DR-11 |
<!-- /areas -->

## Proof

Acceptance lines no test can prove, as [test-data-formats.md](../../../workflow/test-data-formats.md#acceptance-lines-and-what-proves-them) says. `walk` is a walk through the app by hand, on the sign-off page of the next chunk that names the story.

| Line | By |
| --- | --- |
| DR-01.7 | walk |
| DR-02.5 | walked 38h2 |
| DR-02.6 | walked 38h2 |
| DR-03.9 | walk |
| DR-04.5 | walk |
| DR-07.6 | walked 38h2 |
| DR-07.7 | walked 38h2 |
| DR-07.10 | walked 38h2 |
| DR-07.12 | walked 38h2 |
| DR-08.7 | walk |
| DR-09.6 | walked CH-89 |
| DR-11.6 | walked CH-89 |
| DR-12.5 | walked CH-89 |
| DR-13.6 | walked CH-89 |
| DR-15.5 | walk |
| DR-18.6 | walked 38h3 |

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- **2026-12-09.** CH-89's legal fixes: the GDPR proof pause and UK restart, undo, the post letter's date, arrival-date classes, weekend and holiday due dates, post days changed, reminder waits, and letters kept as sent. Five fixtures and four states; the dead `request-date`, `event-date`, and `d25-late-edge` pointers are gone. DR-07, DR-09, DR-11, DR-12, DR-13.
- **2026-11-16.** One dataset per flow area under D-WF-102: DS-DR-18, 20, 21, 24, 26, 27, 29, 31, 33, and 34 join their area's first dataset, with markers moved to its -1nn and -2nn ranges. Ruleless rows and their fixtures pruned (D-WF-101). No story changed.
- **2026-11-16.** Lean prune under D-WF-101: 58 rules with no leak or loss tie dropped, with their citations. No story changed.
- **2026-11-14.** Fixture prune to kit v0.58's input classes and budget: all seven flow areas go from 112 fixture rows to 30, with one merged Input classes section in formats.md (D-DR-051 to D-DR-055), for DR-02 to DR-20.
- **2026-11-14.** Chunk 38f2: eight states the frames draw (D-DR-049), and plain details in states frames open on (D-DR-050), for DR-02, DR-07, DR-09, DR-10, DR-14, DR-15, DR-18 to DR-20.
- **2026-11-14.** Chunk 38f: rules redrawn as tables, R-DR-01 to R-DR-58 (D-DR-038), and the spec drawn fresh as `shared/` and seven flow folders, DS-DR-17 to DS-DR-32, for DR-01 to DR-20.
- **2026-11-05 to 2026-11-06.** Changed with chunks 27 to 30 and 26, and the second E2E run's findings (E2E-003 to E2E-021). The changes are in the git history of the old `test-data.md`.
- **2026-11-04.** The first draft.

## Dropped

Rows the owner dropped as not worth testing. The designer never proposes them again, and their IDs are never reused.

| ID | What | Why | Dropped |
| --- | --- | --- | --- |
| R-DR-69 | The 1,800-character draft limit is measured on the whole encoded… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-70 | The clipboard is a fake that records its text; an over-long draft… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-71 | Kind-limit fixtures make a second request of a kind while the first… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-128 | A detail I give for a letter is blank when it holds only white… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-10 | User emails sit on `example.com`, `example.org`, or `example.net`… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-11 | Names are invented, never a public figure, and include diacritics and… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-20 | Each dataset injects a fixed today with a time zone, `2026-05-14` (a… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-21 | Request histories are placed relative to that today, so a dataset can… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-37 | An overview fixture opens twice with only today moved forward, so a… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-60 | Today is the local day in the dataset's time zone; a fixture that… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-137 | A skip-list name is folded the way DR-04 matches names:; case, and… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-67 | Letter checks compare against the shipped template for the law and… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-72 | Late fixtures sit on the due date and on the day after; a request is… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-74 | Each event in a history fixture has its own date and a note canary… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-76 | Reminder and complaint checks assert each date and missing item by… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-77 | Complaint fixtures cover each mix of letters the plugin holds… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-78 | Check-date fixtures close an erasure on 2026-05-14 and expect… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-147 | The regulator reference and reply notes have no length limit; they… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-148 | Move fixtures change where I live before a complaint starts.; And… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-41 | Mail drafts are `mailto:` URIs per RFC 6068; fixtures cover subject… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-42 | Typed emails are checked as an addr-spec under RFC 5322 section… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-43 | Form addresses are `https` URLs per RFC 3986; fixtures hold `http`, a… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-44 | Uplink domains include an internationalized domain and its punycode… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-45 | Domain matching uses the Public Suffix List as published; a trap… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-46 | Dates are ISO 8601 calendar dates; deadline fixtures hold 31 January… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-47 | Deadline fixtures record both the calendar-month due date and the… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-48 | Holiday fixtures use only holidays fixed and published for that year… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-49 | Countries are ISO 3166-1 alpha-2 codes, covering every EU and EEA… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-50 | Letters are plain UTF-8 text; fixtures hold right-to-left text… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-51 | Public Suffix List private-section fixtures: `a.github.io` does not… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-52 | Trap domains rely only on long-standing Public Suffix List entries… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-53 | Search fixtures hold the NFC and NFD forms of a name (UAX #15) and… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-54 | Name-match fixtures differ only in case, or in blank characters at… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-56 | Each export row has one cell for its letters as sent and one for its… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-57 | Letter-check fixtures drop, in turn, the kind, the article, and the… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-63 | Blank fixtures use each Unicode `White_Space` character, alone and at… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-90 | Bracket-blank fixtures cover:; the template's own blanks left in; one… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-101 | Where an accepted rule names fixtures for one input's values, its… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-110 | German states are ISO 3166-2 codes, all 16 from `DE-BW` to `DE-TH`… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-66 | Payload fixtures hold malformed services: no name, no domain, a blank… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-87 | A service keeps its first 20 usable domains, in payload order, after… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-92 | Remove-then-hand-over fixtures remove a company from each origin.… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-93 | Hand-over input classes run against the shipped test list with my… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-123 | Ticks, status, and a reminder's missing list follow only what I tick… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-61 | Seven-day fixtures put due dates at today minus one, today, today… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-62 | Next-step fixtures hold every kind of candidate at once, and remove… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-16 | Each dataset has a fixed seed, `4417` by default, and a manifest… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-22 | Every dataset names the journey state it starts from, and a seeded… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-23 | Four fixed personas are reused across datasets: one for an EU… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-24 | The counts for each size profile are fixed in the spec; changing one… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-25 | The shipped law rows (laws, deadline rules, regulators) are used as… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-26 | Real service names and their public domains, such as `netflix.com`… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-27 | Real names may appear as the shipped rows name them:; countries with… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-36 | Each limit in the stories gets one fixture at it and one past it… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-59 | The test list holds each contact shape at least once (email only… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-73 | Pause fixtures record in the manifest the due date after proof: a… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-89 | Undo goes back one change only. A second undo in a row is not offered… | D-WF-101 lean prune | 2026-11-16 |
| R-DR-102 | Pause fixtures record in the manifest the status before the ID ask… | D-WF-101 lean prune | 2026-11-16 |
