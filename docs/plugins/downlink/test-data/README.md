# Downlink test data

Written blind from the overview, stories, flows, and the rules in [core.md](core.md) and [formats.md](formats.md). Redrawn in chunk 38f as one folder per flow area, on top of [shared/](shared/README.md). Process: [test-data-process.md](../../../workflow/test-data-process.md).

Updated: 2026-11-16

Status: drawn fresh in 38f; DS-DR-17 to DS-DR-34 are built, and 38f2 retired the old DS-DR-1 to DS-DR-16.

## Areas

Each folder holds one flow area's rules, datasets, states, topic files with input classes and edge cases, and gaps. The rules every area shares are in [core.md](core.md) and [formats.md](formats.md), and the shared spec in [shared/](shared/README.md).

<!-- areas -->
| File | Flows | Datasets | Stories |
| --- | --- | --- | --- |
| [core.md](core.md) | Every area | none | none |
| [formats.md](formats.md) | Every area | none | none |
| [ask.md](ask.md) | Ask | DS-DR-23, DS-DR-24 | DR-02, DR-06, DR-07, DR-08, DR-10 |
| [follow-up.md](follow-up.md) | Follow up | DS-DR-28, DS-DR-29 | DR-02, DR-12, DR-13, DR-14, DR-15 |
| [hand-over.md](hand-over.md) | Hand-over from Uplink | DS-DR-22 | APP-37, DR-05, DR-17, GM-33 |
| [optional-ai/](optional-ai/README.md) | Optional AI | DS-DR-32, DS-DR-33, DS-DR-34 | DR-18, DR-19, DR-20 |
| [overview.md](overview.md) | Overview | DS-DR-17, DS-DR-18 | DR-01, DR-02 |
| [prepare.md](prepare.md) | Prepare | DS-DR-19, DS-DR-20, DS-DR-21 | DR-02, DR-03, DR-04, DR-07, DR-08, DR-17 |
| [records.md](records.md) | Records | DS-DR-30, DS-DR-31 | DR-10, DR-16, DR-17 |
| [shared/](shared/README.md) | none of its own; every flow area starts from it | none | DR-01, DR-02, DR-03, DR-04, DR-05, DR-06, DR-07, DR-08, DR-09, DR-10, DR-11, DR-12, DR-13, DR-14, DR-15, DR-16, DR-17, DR-18, DR-19, DR-20 |
| [wait/](wait/README.md) | Wait | DS-DR-25, DS-DR-26, DS-DR-27 | DR-09, DR-10, DR-11 |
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
| DR-09.6 | walk |
| DR-11.6 | walk |
| DR-12.5 | walk |
| DR-13.6 | walk |
| DR-15.5 | walk |
| DR-18.6 | walked 38h3 |

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- **2026-11-16.** Lean prune under D-WF-101: 58 rules with no leak or loss tie dropped, with their citations. No story changed.
- **2026-11-14.** Fixture prune to kit v0.58's input classes and budget: all seven flow areas go from 112 fixture rows to 30, with one merged Input classes section in formats.md (D-DR-051 to D-DR-055), for DR-02 to DR-20.
- **2026-11-14.** Chunk 38f2: eight states the frames draw (D-DR-049), and plain details in states frames open on (D-DR-050), for DR-02, DR-07, DR-09, DR-10, DR-14, DR-15, DR-18 to DR-20.
- **2026-11-14.** Chunk 38f: rules redrawn as tables, R-DR-01 to R-DR-58 (D-DR-038), and the spec drawn fresh as `shared/` and seven flow folders, DS-DR-17 to DS-DR-34, for DR-01 to DR-20.
- **2026-11-05 to 2026-11-06.** Changed with chunks 27 to 30 and 26, and the second E2E run's findings (E2E-003 to E2E-021). The changes are in the git history of the old `test-data.md`.
- **2026-11-04.** The first draft.

## Dropped

Rows the owner dropped as not worth testing. The designer never proposes them again, and their IDs are never reused.

| ID | What | Why | Dropped |
| --- | --- | --- | --- |
| R-DR-69 | The 1,800-character draft limit is measured on the whole encoded `mailto:` URI; fixtures sit at 1,800 and 1,801, also with non-ASCII text, so encoded and typed lengths differ | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-70 | The clipboard is a fake that records its text; an over-long draft asserts the whole letter is on it before the draft opens | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-71 | Kind-limit fixtures make a second request of a kind while the first is open, closed done, and closed given up; only the open one blocks | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-128 | A detail I give for a letter is blank when it holds only white space.<br>• As DR-04 defines blank: the no-break space and other Unicode white space<br>• Zero-width marks are not blank | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-10 | User emails sit on `example.com`, `example.org`, or `example.net`, one per persona per company where a story needs it, such as `rhea.marlow+shop@example.com` | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-11 | Names are invented, never a public figure, and include diacritics and non-Latin scripts | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-20 | Each dataset injects a fixed today with a time zone, `2026-05-14` (a Thursday) in `Europe/Berlin` by default; nothing reads the real clock | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-21 | Request histories are placed relative to that today, so a dataset can hold requests due within seven days, late, paused, extended, or closed | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-37 | An overview fixture opens twice with only today moved forward, so a request that went late while the app was closed shows as late | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-60 | Today is the local day in the dataset's time zone; a fixture that hangs on a day boundary runs at 23:30 and at 00:30 local, where the UTC date differs | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-137 | A skip-list name is folded the way DR-04 matches names:<br>• case, and NFC<br>• Unicode blank characters at either end, but not zero-width marks | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-67 | Letter checks compare against the shipped template for the law and kinds:<br>• only the company, today, the due date, and my details are filled in<br>• no test asserts wording of its own | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-72 | Late fixtures sit on the due date and on the day after; a request is late only from the day after its due date | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-74 | Each event in a history fixture has its own date and a note canary numbered in date order, so order and undo are read from the canaries | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-76 | Reminder and complaint checks assert each date and missing item by value from the request's history, never from the template | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-77 | Complaint fixtures cover each mix of letters the plugin holds (request, reminders) and items I keep (reply), and assert which list each lands on | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-78 | Check-date fixtures close an erasure on 2026-05-14 and expect 2026-11-14 by default; one check falls on today and one on tomorrow, and only today's is due | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-147 | The regulator reference and reply notes have no length limit; they are tested at 500 characters and expected whole | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-148 | Move fixtures change where I live before a complaint starts.<br>• And after it is marked sent<br>• To a covered place, and to an uncovered country | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-41 | Mail drafts are `mailto:` URIs per RFC 6068; fixtures cover subject and body encoding, line breaks, non-ASCII text, and a letter near common URI length limits | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-42 | Typed emails are checked as an addr-spec under RFC 5322 section 3.4.1; fixtures hold near misses and valid unusual forms, such as plus tags and subdomains | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-43 | Form addresses are `https` URLs per RFC 3986; fixtures hold `http`, a bare domain, a `javascript:` scheme, and an internationalized domain per RFC 5890 | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-44 | Uplink domains include an internationalized domain and its punycode form (RFC 3492), a subdomain, and mixed case, matched as one company where the story says so | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-45 | Domain matching uses the Public Suffix List as published; a trap domain on a real top-level domain uses a real service's public domain, otherwise `.test` | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-46 | Dates are ISO 8601 calendar dates; deadline fixtures hold 31 January plus one month, 29 February, a send on 31 December, and both EU daylight-saving switches | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-47 | Deadline fixtures record both the calendar-month due date and the next-working-day one, and assert the one the shipped law row picks | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-48 | Holiday fixtures use only holidays fixed and published for that year, such as the UK late May bank holiday in 2026 | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-49 | Countries are ISO 3166-1 alpha-2 codes, covering every EU and EEA member, the UK, and at least one uncovered country | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-50 | Letters are plain UTF-8 text; fixtures hold right-to-left text, emoji, combining marks, and very long fields | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-51 | Public Suffix List private-section fixtures: `a.github.io` does not match `b.github.io`, and `github.io` or `co.uk` on its own matches only itself | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-52 | Trap domains rely only on long-standing Public Suffix List entries, such as `co.uk` and `github.io`, so a list update cannot flip a result | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-53 | Search fixtures hold the NFC and NFD forms of a name (UAX #15) and mixed case, so `bucher` finds both forms of `Bücher` | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-54 | Name-match fixtures differ only in case, or in blank characters at either end: spaces, a tab, and a no-break space | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-56 | Each export row has one cell for its letters as sent and one for its history, in date order, with an undo as its own event | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-57 | Letter-check fixtures drop, in turn, the kind, the article, and the due date, from a reworded letter and from a hand-edited one | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-63 | Blank fixtures use each Unicode `White_Space` character, alone and at either end. The zero-width marks U+200B, U+200C, U+200D, U+2060, U+FEFF, and U+180E are content | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-90 | Bracket-blank fixtures cover:<br>• the template's own blanks left in<br>• one blank at the end of a huge edit<br>• a blank typed by hand, `[sic]`, and `[1]`<br>• full-width and unclosed brackets | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-101 | Where an accepted rule names fixtures for one input's values, its class rows meet it.<br>• Such as R-DR-36, R-DR-46 to R-DR-48, R-DR-60, and R-DR-73<br>• Each value is tested once, where the input's rule lives | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-110 | German states are ISO 3166-2 codes, all 16 from `DE-BW` to `DE-TH`, each with its own shipped regulator row | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-66 | Payload fixtures hold malformed services: no name, no domain, a blank domain, a URL, an IP address, a trailing dot, and a duplicated domain | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-87 | A service keeps its first 20 usable domains, in payload order, after the dropped ones go and trailing dots are removed | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-92 | Remove-then-hand-over fixtures remove a company from each origin.<br>• Uplink, the list, typed with domains, and typed with no domain | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-93 | Hand-over input classes run against the shipped test list with my list empty (`downlink-lives-gb`).<br>• One test walks the rows, with no stored state | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-123 | Ticks, status, and a reminder's missing list follow only what I tick, never the answer | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-61 | Seven-day fixtures put due dates at today minus one, today, today plus seven, and today plus eight, each on a weekday, so no weekend shift moves them | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-62 | Next-step fixtures hold every kind of candidate at once, and remove the winner one at a time through the user's own actions | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-16 | Each dataset has a fixed seed, `4417` by default, and a manifest listing each persona, company, request, date, and story covered | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-22 | Every dataset names the journey state it starts from, and a seeded state may stand in for clicking through earlier steps | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-23 | Four fixed personas are reused across datasets: one for an EU country, one for an EEA country outside the EU, one for the UK, and one for an uncovered country | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-24 | The counts for each size profile are fixed in the spec; changing one is a spec change | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-25 | The shipped law rows (laws, deadline rules, regulators) are used as shipped; only an edge-case fixture breaks one, on purpose | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-26 | Real service names and their public domains, such as `netflix.com`, may appear, so matching against the list and the hand-over can be tested | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-27 | Real names may appear as the shipped rows name them:<br>• countries with their ISO codes<br>• GDPR and UK GDPR with article numbers, and German states<br>• regulators such as the ICO, CNIL, and Irish DPC | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-36 | Each limit in the stories gets one fixture at it and one past it:<br>• one open request per kind per company, and one suggested reminder<br>• day 14 after a reminder, and the law's extension limit | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-59 | The test list holds each contact shape at least once (email only, form only, post only, all three), each entry with a domain, a region, and a check date | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-73 | Pause fixtures record in the manifest the due date after proof: a whole new period from the proof date, by the shipped row, with any earlier extension dropped | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-89 | Undo goes back one change only. A second undo in a row is not offered until a new change is recorded | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-DR-102 | Pause fixtures record in the manifest the status before the ID ask, and assert the request returns to it after proof | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
