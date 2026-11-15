# Uplink test data

Written blind from the overview, stories, flows, and [the rules](core.md) on 2026-10-28. Process: [test-data-process.md](../../../workflow/test-data-process.md).

Updated: 2026-11-16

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
| [assess/](assess/README.md) | Assess; Advanced options (own domain and the IMAP door) | DS-GM-27, DS-GM-28 | GM-01, GM-02, GM-13, GM-24, GM-26 |
| [assistant.md](assistant.md) | Optional assistant | DS-GM-24 | GM-05, GM-28, GM-29, GM-30 |
| [discover.md](discover.md) | Discover and categorize | DS-GM-29 | GM-13, GM-14, GM-15, GM-32 |
| [forwarding.md](forwarding.md) | Forwarding and filters | DS-GM-35 | GM-11, GM-12 |
| [guides-tab.md](guides-tab.md) | Find guides in bulk | none | GM-35, GM-36, GM-37, GM-38, GM-39, GM-40, GM-41 |
| [move/](move/README.md) | Move mail, contacts, and calendar | DS-GM-32, DS-GM-33, DS-GM-34 | GM-07, GM-08, GM-09, GM-10, GM-26 |
| [notify.md](notify.md) | Notify contacts | DS-GM-36 | GM-19, GM-20, GM-30 |
| [provider/](provider/README.md) | Choose a provider; Set up the new account | DS-GM-30, DS-GM-31 | GM-03, GM-04, GM-06, GM-24 |
| [retire/](retire/README.md) | Monitor stragglers; Retire Gmail | DS-GM-37, DS-GM-38 | GM-21, GM-22, GM-23 |
| [shared/](shared/README.md) | Every area | DS-GM-39 | GM-11, GM-20, GM-21, GM-23 |
| [updates/](updates/README.md) | Guided account updates; Advanced options (the export) | DS-GM-23 | GM-16, GM-17, GM-18, GM-27, GM-31, GM-33, GM-34 |
<!-- /areas -->

## Datasets

Each generated dataset comes with a ground-truth manifest. The manifest holds:

- the expected counts for messages, threads, labels, contacts, calendars, and events;
- the expected services, each with a category and the kinds of mail that match;
- the expected filters and labels.

The generator writes the manifest from the seed. Passing runs compare against it.

## Rules by category

Rules are tables with an ID and a category, in the file they belong to: [core.md](core.md), [formats.md](formats.md), and each flow-area folder's `rules.md`. 

## Proof

Acceptance lines no test can prove, as [test-data-formats.md](../../../workflow/test-data-formats.md#acceptance-lines-and-what-proves-them) says. `walk` is a walk through the app by hand, on the sign-off page of the next chunk that names the story. A rule's ID means that rule's one test covers the line in every state: R-GM-27 for each step that finishes with AI off.

| Line | By |
| --- | --- |
| GM-26.2 | walked 38j |
| GM-03.5 | walked 38j2 |
| GM-06.4 | walk |
| GM-07.5 | walked 38j2 |
| GM-08.4 | walk |
| GM-09.4 | walk |
| GM-10.3 | walk |
| GM-11.4 | walk |
| GM-12.3 | walked 38j2 |
| GM-19.3 | walked 38j2 |
| GM-20.11 | walked 38j2 |
| GM-21.8 | walked 38j3 |
| GM-22.3 | walk |
| GM-23.7 | walked 38j3 |
| GM-23.2 | walked 38j3 |
| GM-23.3 | walked 38j3 |
| GM-23.9 | walked 38j3 |
| GM-29.16 | 37a |
| GM-01.7 | R-GM-27 |
| GM-02.6 | R-GM-27 |
| GM-03.6 | R-GM-27 |
| GM-04.5 | R-GM-27 |
| GM-06.5 | R-GM-27 |
| GM-07.7 | R-GM-27 |
| GM-08.5 | R-GM-27 |
| GM-09.5 | R-GM-27 |
| GM-10.5 | R-GM-27 |
| GM-11.6 | R-GM-27 |
| GM-12.4 | R-GM-27 |
| GM-13.10 | R-GM-27 |
| GM-14.9 | R-GM-27 |
| GM-15.4 | R-GM-27 |
| GM-16.16 | R-GM-27 |
| GM-34.8 | R-GM-27 |
| GM-17.4 | R-GM-27 |
| GM-18.6 | R-GM-27 |
| GM-31.14 | R-GM-27 |
| GM-32.7 | R-GM-27 |
| GM-19.4 | R-GM-27 |
| GM-21.9 | R-GM-27 |
| GM-22.4 | R-GM-27 |
| GM-23.8 | R-GM-27 |
| GM-24.3 | R-GM-27 |
| GM-26.8 | R-GM-27 |
| GM-27.5 | R-GM-27 |
| GM-33.5 | R-GM-27 |

## Refresh history

Newest first. One line per refresh: the day, what changed, and the stories it was for.

- **2026-11-16.** Lean prune under D-WF-101: 75 rules with no leak or loss tie dropped, with their citations; R-GM-27 kept for the AI-off proof rows; G-GM-04 closed by the drop of R-GM-52. No story changed.
- **2026-11-14.** Guides tab parked until 37b starts (D-APP-048): its 70 checks, 19 input classes, 11 fixtures, 9 `gmail-gtab-` states, and DS-GM-25 and DS-GM-26 leave the spec, and its rules stay. R-GM-57 to R-GM-59 are parked until 37a, with the 4 `claude-reply` classes, `catalog-toml`, and the assistant's `gmail-ask-claude` state and its 3 checks. G-GM-01 is Q-113. GM-29, GM-35 to GM-41.
- **2026-11-14.** Fixture prune, second batch: notify, assistant, provider go from 50 fixture rows to 10, their format classes join formats.md, and GM-19 is Risk: high (D-GM-104), for GM-03 to GM-06, GM-19, GM-20, GM-28 to GM-30.
- **2026-11-14.** Fixture prune to kit v0.58's input classes and budget: guides-tab, retire, assess, move, updates, discover go from 164 fixture rows to 29, formats.md gains one merged Input classes section (D-GM-101 to D-GM-103), for GM-01, GM-07, GM-13, GM-16, GM-21, GM-23, GM-26, GM-27, GM-35 to GM-41.
- **2026-11-13, 38e3.** Ten states the screens draw (a held copy, Proton's contacts and check, the IMAP door, Retire with proposals, twelve told), R-GM-159 and R-GM-160, three answers from the code. GM-07, GM-08, GM-10 to GM-12, GM-20 to GM-23, GM-26, GM-30.
- **2026-11-13, 38e2.** Every remaining screen, app scenario, and test moved to DS-GM-23 to DS-GM-39; the shared states are redefined on them under their names. DS-GM-01, DS-GM-05 to DS-GM-15, and DS-GM-17 retired, with their fixtures and about 40 states; the live screens keep the screens' GreenMail, now seeded from DS-GM-32, DS-GM-36, and DS-GM-37. GM-03 to GM-12, GM-19 to GM-23.
- **2026-11-13, 38e.** Provider, Move, Forwarding, Notify, Monitor, Retire, and the shared spec drawn fresh as `provider/`, `move/`, `forwarding/`, `notify/`, `retire/`, and `shared/`: DS-GM-30 to DS-GM-39, R-GM-107 to R-GM-158, 33 answers (D-GM-096 to D-GM-099); GM-06, GM-07, GM-21 tagged high. Built beside DS-GM-01, DS-GM-05 to DS-GM-15, and DS-GM-17, which 38e2 retires. GM-03, GM-04, GM-06 to GM-12, GM-19 to GM-23.
- **2026-11-13, 38d2.** The Assess, IMAP-door, and Discover screens and tests moved to DS-GM-27 to DS-GM-29, and `gmail-ask-why` to DS-GM-29. DS-GM-02 to DS-GM-04 and DS-GM-18 retired, with their old fixtures and 13 states. DS-GM-01, DS-GM-10, DS-GM-14, and DS-GM-17 stay as bases until 38e. GM-01, GM-02, GM-13 to GM-15, GM-26, GM-28, GM-32.
- **2026-11-13, 38d.** Assess, Advanced options, and Discover and categorize drawn fresh as the `assess/` and `discover/` folders: DS-GM-27 to DS-GM-29 over DS-GM-23, R-GM-94 to R-GM-106, 12 answers (D-GM-093 to D-GM-095). Built beside DS-GM-01, DS-GM-17, and DS-GM-18, which 38d2 and 38e retire. GM-01, GM-02, GM-13 to GM-15, GM-24, GM-26, GM-32.
- **2026-11-13, 38c2.** The screens and tests moved to DS-GM-23 and DS-GM-24, and DS-GM-16, DS-GM-19, DS-GM-20, and DS-GM-21 retired. Four refreshes added the no-model, ask-each-time, no-tools, and mine-over-ours states; S9 and S10 became Facebook and GitHub; R-GM-89 to R-GM-93 (D-GM-092). GM-05, GM-16, GM-28 to GM-31, GM-39.
- **2026-11-13, 38c.** Guided account updates, Optional assistant, and Find guides in bulk drawn fresh as the `updates/`, `assistant/`, and `guides-tab/` folders: DS-GM-23 to DS-GM-26, R-GM-67 to R-GM-88, and 24 answers (D-GM-087 to D-GM-091). DS-GM-23 and DS-GM-24 are built beside DS-GM-10, DS-GM-16, and DS-GM-19 to DS-GM-21, which 38c2 retires. GM-05, GM-16 to GM-18, GM-27 to GM-31, GM-33 to GM-41.
- **2026-11-13, later.** Chunk 38b: core.md's and formats.md's rules drawn fresh as tables, R-GM-19 to R-GM-66, accepted by Ken by category (D-GM-086). R-GM-01 to R-GM-18 retire as 38c to 38e redraw their files.
- **2026-11-13.** The Guides tab and Claude. New guides-tab/ folder with DS-GM-22, one short file per part and topic; DS-GM-16 gains the Claude path; core.md gains the Claude stub's sources. Rules proposed, waiting for Ken. GM-16, GM-29, GM-35 to GM-41.
- **2026-11-09.** Seven journey states the frames show and no scenario held: an own guide updated with an added task, an own note, a provider picked, two Move steps, and two Overview states, with four rules. Chunk 35e (GM-02 to GM-04, GM-07 to GM-13, GM-16, GM-31).

- **2026-11-07, later.** For GM-15 and GM-16. Ken accepted its 11 proposed rules.
  - The order by mail inside a category in DS-GM-04, DS-GM-17, DS-GM-18, and DS-GM-19, with step 5 of the export script reversed.
  - DS-GM-20's guides follow the category rules, with one-line Other emails and no Delete guide.
  - 8 `unsub-` fixtures for the unsubscribe link from the user's mail, kept out of the export and the hand-over.
- **2026-11-07.** DS-GM-10, DS-GM-16, DS-GM-19, DS-GM-20, their fixtures, two journey states, and the gaps, for task tabs and the suggested task (GM-16, GM-27, GM-29, GM-31, GM-34). Ken accepted its proposed rules.
- **2026-11-06.** DS-GM-02, DS-GM-17, and the scan fixtures, for the changed GM-01 and GM-13. DS-GM-21 was added for GM-33. Ken accepted its proposed rules.
  - The advanced-mode halves were removed (E2E-048), and DS-GM-19's and DS-GM-20's guide lines moved to unit tests on their own catalog (E2E-049).
  - DS-GM-09's Monitor states moved to a readable provider (E2E-050), and a contact with two emails uses the preferred one (E2E-051).
- **2026-11-05.** GM-24 and GM-26. Every dataset gained its `Starts from:` line, and every fixture its Reach.
- **2026-11-03.** `gmail-advanced-mbox-import` was dropped, since a bare mbox is not a separate door. Later, DS-GM-16, its fixtures, two journey states, and the gaps, for the changed GM-29. Ken accepted its proposed rules.
- **2026-11-02.** The folder list, the address gap, and Compare two were brought in line with what had been decided.
- **2026-11-01.** DS-GM-16, its fixtures, a journey state, and the gaps, twice, for the changed GM-29. Ken accepted the proposed rules of each.
- **2026-10-30.** DS-GM-11, its fixtures, a journey state, and the gaps, for the changed GM-20.
- **2026-10-29.** Four refreshes:
  - The guide lines in DS-GM-10, DS-GM-16, and DS-GM-19, for sections and a pasted note. Ken accepted its proposed rules.
  - DS-GM-10, DS-GM-18, DS-GM-19, the add fixtures, the checklist states, and the gaps, for the changed GM-18, GM-27, and GM-32.
  - DS-GM-19, the export state, and the guide fixtures, with DS-GM-20 added, for the changed APP-24, GM-16, GM-27, and GM-31.
  - DS-GM-13, the address fixtures, `gmail-setup-paused`, and the address gap, for the changed GM-06 and GM-24.
- **2026-10-28.** The first draft, and three refreshes:
  - After the rules were reviewed.
  - DS-GM-12, DS-GM-13, DS-GM-16, and their fixtures, states, and gaps, for the revised GM-03, GM-04, GM-05, and GM-24.
  - DS-GM-17, DS-GM-18, and DS-GM-19, and the GM-13 lines of DS-GM-04, DS-GM-10, and DS-GM-16, for the accepted GM-13, GM-27, GM-28, and GM-32. A separate categorization mailbox was drafted and left out: it would replace DS-GM-17, which chunk 9 already builds.

## Dropped

Rows the owner dropped as not worth testing. The designer never proposes them again, and their IDs are never reused.

| ID | What | Why | Dropped |
| --- | --- | --- | --- |
| R-GM-149 | No run changes anything at Google: Takeout and the delete page go to the link stand-in, and the Gmail-side stand-in logs no write in any retire or finished state | Ken, 38j3 chunk end, 2026-11-15: hard to test and prove; Finish has no network code. | 2026-11-15 |
| R-GM-98 | The IMAP stand-in accepts one fake app password and refuses any other (R-GM-53), echoing the typed text; it also runs with an untrusted certificate and as plaintext only | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-180 | Values for the `takeout-*`, `mbox`, and `message` classes are built from DS-GM-27 `tiny`<br>• They use seed `20261028` and carry `DLPH-D27-`<br>• Values for the `gmail-imap` classes come from DS-GM-28 `tiny` and carry `DLPH-D28-`<br>• No file or journey state is stored for any of them | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-181 | The IMAP stand-in can send BYE, or reply `NO [UNAVAILABLE]` with `[ALERT]` text, at a set share of the scan, and can change one folder's UIDVALIDITY between sessions | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-74 | A non-Claude model is a loopback stub that plays scripted replies by name speaking the Ollama API, or OpenAI-compatible chat for a cloud model | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-75 | The MCP search and read stubs (R-GM-64) are connected and allowed one at a time, so one home runs both, either, neither, and none connected | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-76 | A search reply mixes https on the service's site, https elsewhere, `http:`, a subdomain, a confusable or Punycode lookalike (TS #39), and more than three https results | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-79 | Each stub page carries `DLPH-D24-PAGE-<n>`, so a source counts only when the read stub's log shows that page was read | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-92 | The model-reply limit is tested at exactly 256 KB and one byte over.<br>• Measured as the bytes the stub sends<br>• Over the limit is refused with a message; nothing is saved | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-224 | The model stub and the MCP search and read stubs each send, by script name:<br>• An error, a timeout, or a cut-off reply<br>• A reply not in their API's shape | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-34 | Services may use their real public domain, such as netflix.com, for grouping and catalog hits; each dataset mixes them with invented `.test` services for the unknown path | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-37 | Every dataset names a fixed today; neither the generator nor the app under test reads the clock for it | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-38 | A dataset comes from a fixed default seed; the same seed and size profile give the same bytes | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-39 | Each dataset starts in its own empty app home, and nothing carries over between datasets | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-97 | The Gmail IMAP stand-in serves DS-GM-23's mailbox for the same seed and profile, so both doors give the same mail counts and scan rows | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-104 | Bulk-platform mail names the organization in From, and the platform in Return-Path, DKIM `d=`, and Received; the platforms are `sendgrid.net` and the invented `blastmail.test` | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-67 | DS-GM-23's fixed today is 2026-11-13 in Australia/Sydney; mail dates are planted in UTC and other offsets, and shown in Sydney | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-71 | Own guides, notes, and added-task names mix the persona name scripts, edge blank characters (space, tab, U+00A0, U+3000), and case-only twins | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-102 | DS-GM-29's manifest gives each row's count, years, kinds, and category, with the markers of the messages behind each kind | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-105 | Fixture catalog v2 also changes the category of one DS-GM-29 service the user moved and one they did not | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-106 | Category moves, the user's order, added services, and hidden explanations are checked again after a restart in the same app home | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-47 | Labels and Gmail categories sit in `X-Gmail-Labels`, comma-separated, as Takeout writes it; the shape check confirms the label names, and the data never guesses them | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-48 | List headers follow RFC 2369 and RFC 2919, one-click unsubscribe RFC 8058, and `mailto:` RFC 6068 | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-49 | `Date` headers span offsets from -1200 to +1400, plus `-0000` and obsolete zone names, and `From ` lines use the asctime form in UTC | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-52 | The Gmail IMAP stand-in speaks IMAP4rev1 (RFC 3501), with Gmail's X-GM-EXT-1 as Google's IMAP extensions page gives it | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-53 | A refused app password gets `NO [AUTHENTICATIONFAILED]` (RFC 5530) | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-54 | A checklist export is UTF-8: Markdown per CommonMark 0.31.2, CSV per RFC 4180, and a shape check parses both back | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-56 | Links are URLs per RFC 3986; "same site" is the registrable domain by the Public Suffix List, and IDN hosts (RFC 5891) appear in both U-label and A-label form | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-57 | The Claude stand-in follows the App's R-APP-29, plus web search and web fetch results (parked, D-APP-048) | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-58 | The Claude stand-in returns the documented errors (401 authentication_error, 402 billing_error, 429 rate_limit_error, 504 timeout_error, 529 overloaded_error) in the `error` object with a `request_id` (parked, D-APP-048) | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-62 | GM-20 sends by SMTP submission (RFC 6409) from the new address, or the user sends a prepared message; GM-21 reads the new Inbox over IMAP read-only, or a newer Takeout | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-63 | Filters come from Gmail's filter export, an XML file in the archive's Mail folder with "filter" in its name; an archive without one is a case of its own | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-64 | The user's own web tools are MCP servers over HTTP | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-65 | The shipped catalog is one TOML file per service, and the shape check reads it back | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-66 | One small Takeout has its folder and file names in another language, as an account's language sets them | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-134 | DS-GM-35's filter export follows Gmail's Export on Filters (Google's "Create rules to filter your emails")<br>• it uses every criterion and action Ken's shape check finds<br>• and never guesses a property name (R-GM-47, R-GM-63) | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-136 | The forwarding mark, the keep-a-copy choice, and each filter and label mark are checked again after a restart in the same app home | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-137 | Google's forwarding confirmation is planted in DS-GM-39's INBOX, from `forwarding-noreply@google.com`, with a fake code `DLPH-D35-CODE-<n>` and a link to `.invalid` | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-80 | Spend and estimates are asserted by how they relate.<br>• Estimate to cap, spend to cap plus the service started, check below find<br>• Dollars are checked only against a fixture price table | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-81 | Each Claude-stub script returns fixed token usage, so the same run gives the same spend | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-82 | Cap classes sit on the edges: a total equal to the cap, one cent over, a first service alone over, $0.00, and the largest the field takes | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-84 | Checked dates sit around the 12-month line, 2025-11-13, in Sydney and in UTC, and on the same day as ours | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-85 | Stop, app close, AI off, and Claude disconnect are triggered at a fixed reply of a stub script, never by a timer | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-87 | Guides written to the scratch catalog are for real-domain DS-GM-23 services with marker-free stub text, so R-GM-42 can run on the scratch copy | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-88 | `typical` gives Find new about 150 rows and Review 120 found guides over three runs | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-155 | A build check finds the shipped list's write flag set for Fastmail, Zoho, and Mailfence, and unset for Proton and Tuta | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-159 | The provider stand-in gains `hold`.<br>• It delays its reply to the APPEND into one named folder<br>• It does so once its kept count reaches a set share<br>• The share is of the manifest's selected count<br>• It holds until the test releases it<br>• It keeps nothing it has not answered | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-160 | A held state is frozen by the stand-in, never by a sleep.<br>• Its build checks each named folder row and the progress share<br>• It checks them before the screen is shown<br>• It fails, not the screen, if the app's folder order leaves another status there | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-138 | DS-GM-36's cards mix vCard 3.0 `TYPE=pref` and 4.0 `PREF=1`.<br>• Two emails with no pref, no email, a malformed email<br>• An IDN domain, a non-ASCII local part, a case-only twin<br>• The user's own card | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-141 | The SMTP stand-in plays scripted per-recipient replies with RFC 5321 §4.2 codes and RFC 3463 enhanced codes, and a 100-recipient limit (§4.5.3.1.8) | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-142 | A recipient the stand-in accepted (250) is never sent to again, whether on Retry, after a dropped connection, or after a quit and restart | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-110 | App runs read the shipped provider list without writing to it; fixture lists v1 and v2 serve unit runs only, and v2 adds one `.test` provider | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-111 | Price checks assert that the cell names the free tier, or that there is none, and any paid need for a domain or encryption, never an amount | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-112 | The snapshot date shown is the list's own date, never the fixed today or the clock | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-113 | The list's order is the list's own, the same for every persona, setting, and restart | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-114 | Every provider link, on the list or in a setup guide, opens the link stand-in (R-GM-91), which logs it and opens nothing | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-158 | Address lengths follow RFC 5321 §4.5.3.1: a 64-octet local part, 255-octet domain, and 256-octet path, so 254 octets in all; the `new-address` classes sit at each limit and one past | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-233 | A dropped pick is a stored pick of a `.test` provider no list ships.<br>• In unit runs, by fixture list v3, which is v2 without P4<br>• The shipped list is never edited for it | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-234 | The build check reads five one-gap lists, each v1 with one of the five facts blank; each fails, naming the provider and the fact | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-145 | DS-GM-37's new mail is dated 2026-10-29 to 2026-11-12, after DS-GM-27's export stamp; one message carries a Date before the stamp | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-146 | DS-GM-37's manifest says, for each new sender, whether it is proposed, joins a row, or is ignored, with the markers behind it | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-147 | Accepted and dismissed proposals, and whether watching is on, are checked again after a restart, after new mail from the same sender, and after the journey is finished | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-150 | The backup mark, the choice, and finished are checked again after a restart | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-151 | The to-do count on Retire equals the checklist's to-do count in the same state, at 0, 1, 8, and 120 | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-156 | Watch timing runs on a controlled clock the test advances; no run waits 15 real minutes, and launch, timed reads, and Check now are told apart in DS-GM-39's log | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-90 | A state that needs a shipped guide names the real-domain service and what its guide must have; the build fails, not the screen, when the shipped catalog lacks it | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-108 | Whether the app writes mail to a provider is the shipped list's flag, or the manifest's in unit runs; no test infers it from a provider's name | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-109 | A state that needs a provider names it and its write flag (Fastmail writes, Proton does not); the build fails, not the screen, when the shipped list lacks one | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-130 | The new provider is DS-GM-39's loopback stand-in at `newmail.example.net`.<br>• A read-only Inbox over IMAP, and SMTP submission<br>• Its `proton` variant opens no port: only files and the user's word | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-132 | A state that needs Prepare or Move done stores the provider, the new address, and the Move marks as data, and names them; it does not replay those steps | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-157 | DS-GM-39 gains `inbox-drop`, `inbox-flood`, and `imap-auth-refused`; each still refuses and logs every write (R-GM-133) | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-68 | A list-header service plants unsubscribe links of several schemes over several dates, and its newest message has none | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-69 | Each fixture-catalog service lists at least two domains or addresses the archive never uses, so "seen in this archive" can be checked | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-70 | The fixture catalog has a v1 and a v2; v2 changes a tab the user rewrote, changes one named suggestion, and adds a guide v1 lacked | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-72 | Statuses, own guides, added tasks, and hidden help are checked again after a restart and after the v1 to v2 update, in the same app home | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
| R-GM-73 | Downlink is the built-in plugin in the same app home, not a stub; the hand-over is checked by what Downlink lists afterwards | lean prune: no leak or loss tie (D-WF-101) | 2026-11-15 |
