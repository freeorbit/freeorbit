# Catalog tool

The plan for `plugins/uplink/tools/catalog`, the maintainer tool that drafts and refreshes the service files in `plugins/uplink/data/services/`. It is not part of the app, and the plugin does not depend on it. Each run sends only the guides that are missing or outdated. The rules behind it are in [decisions](../../log/decisions/).

Being replaced (2026-11-13). The Guides tab in Uplink (GM-35 to GM-41, D-GM-065) takes over its job, and the tool is removed whole once that is built (D-GM-064). Its trials below still hold for Step 3.

## Flow

```mermaid
flowchart TD
  takeout["Takeout or mbox"] --> scan["scan (Ken runs it)"]
  scan --> candidates["Candidate list, gitignored"]
  candidates --> approve["Ken ticks services"]
  approve --> domains["New domain on a known service: written directly, no model"]
  approve --> status
  state["catalog-state.toml"] --> status["status: missing and outdated"]
  check["check: source pages, no model"] --> state
  status --> plan["plan: one request per service"]
  plan --> model["model: web tools only"]
  model --> apply["apply: validate, write TOML"]
  apply --> review["Ken reads the diff"]
  review --> accept["accept: marks reviewed"]
  accept --> state
```

## Commands

The tool is a Rust crate in the workspace, run with `cargo run -p freeorbit-catalog -- <command>`. It reuses the plugin's mail reader and sender grouping, as `tools/testdata` already depends on the plugin.

| Command | Model | What it does |
| --- | --- | --- |
| `scan <file>` | No | Reads headers from a Takeout or mbox and writes the candidate list. Ken runs this one. Agents never run it on real mail. |
| `status` | No | Lists every service as `current`, `missing`, `outdated` with its reasons, or `draft`. |
| `check` | No | Hashes each cited page and flags the guides whose page changed or whose age passed the limit. |
| `flag <id> <reason>` | No | Puts one guide back in the queue by hand. |
| `categorise` | Yes | Haiku, with no tools, places each new service the mail kinds left with no category, from its name and domains, about 100 to a prompt. The picks go in `.cache/catalog/categories.toml`, and a service is asked once. |
| `plan [--only <id>...] [--limit N] [--batch 5]` | No | Writes one request file for each missing or outdated service, grouped into batches. Skips the rest. |
| `model [--only <id>...] [--limit N] [--batch 5]` | Yes | Categorises, plans, then runs each batch through `claude -p`, and writes what comes back. |
| `apply` | No | Validates the responses and writes each as a draft, outside `data/services/`, so a draft cannot ship. |
| `accept <id>...` | No | After Ken reads a draft, moves it into `data/services/`, marks it reviewed, and records its date and sources. |

The model runs only in `model`, between `plan` and `apply`. Its whole system prompt is [prompt.md](../../../plugins/uplink/tools/catalog/prompt.md), in place of Claude Code's own, so it knows this job and nothing about the project. It reads open web pages, so it holds web search and web fetch and nothing else: no file tool, no shell, no settings, no saved session, and an empty folder (SEC-MODEL). The requests go in the prompt and the replies come back as text, and the tool writes a response for each id in the batch. A different model can replace it later without changing the tool.

## By category

Built in chunk 35b (D-GM-058). Each category asks only what fits it:

| Category | Change email | Other emails | Unsubscribe and Delete account |
| --- | --- | --- | --- |
| Finance, Government, Health, Work, Social, Subscriptions | Full steps | One line, one link | Not asked |
| Shopping, Unsorted | Full steps | Not asked | Not asked |
| Newsletters | Not asked | Not asked | Not asked |

- **A newsletter gets a file and no model.** `apply` writes its name, domains, and category, since its Unsubscribe link comes from the user's own mail (GM-16).
- **Categories come first.** The mail kinds settle what they can, and `categorise` places the rest. A scan keeps the ticks of the list it replaces, so a re-scan only adds what the first missed.
- **The queue runs by importance.** Categories go by weight, as GM-15 orders them, then by message count. A batch holds one category. The count only orders the queue and never reaches a request.
- **The tool sets the suggested task** from the category, and the checks leave a task the request did not ask uncovered.
- **Rules 3** put every reviewed guide back in the queue, so the 13 shipped guides are rewritten without a Delete account guide and with a one-line Other emails.

## Category-first run

Run on 2026-11-07 with Sonnet through `claude -p`, after Ken re-scanned, on the 9 outdated shipped guides and the next 11 by importance, mostly Finance.

| Step | Services | Cost |
| --- | --- | --- |
| Categorise, Haiku, no tools | 390, then the 185 list headers called newsletters | about $0.02 |
| Write guides | 20 asked, 12 answered, 10 passed `apply` | about $1.10 |

- **Haiku called only 19 of the 185 newsletters.** List headers come with nearly any marketing mail, so a newsletter by the kinds alone now goes to `categorise`, and a newsletter's file is a draft Ken accepts.
- **Blocked help sites are the main waste.** Eight services were left out because their pages refused the model's fetch, and two failed a domain check that was right to fail.
- **About $0.05 for each service asked**, or $0.11 for each guide that passed.
- **The New York Times moved to Subscriptions**, since it has paid accounts and a Change email guide.

## Two ways to run it

Commands and the TUI are two doors to the same library functions. The TUI holds no logic of its own, so a person and an agent get the same result.

- **An agent runs commands.** Each one takes its input as arguments and never waits for a keypress. `--json` prints the result as JSON, and a failure exits non-zero with the reason.
- **A person runs the TUI.** `cargo run -p freeorbit-catalog` with no command opens it. With no terminal attached, as under an agent, it prints the help and exits.

The TUI uses `ratatui` and `crossterm`, which only this crate depends on, so the app gains no dependency.

| Screen | What it does | Replaces typing |
| --- | --- | --- |
| Services | Every service with its reasons, grouped by state. Select the ones to run, or flag one with a reason. | `status`, `flag`, `plan --only` |
| Candidates | Browse to a file to scan, then tick services. Counts show here and nowhere else. | `scan`, and editing the list by hand |
| Run | Check pages, plan with a limit, run the model step, and apply, with progress and each failure's reason. | `check`, `plan`, `model`, `apply` |
| Review | Each draft beside its current guide, with its sources. Accept one or many, or flag it to redo. | `accept`, and reading the diff |

The Run screen starts the same model step. If `claude` is not installed, it says so. A session that holds file tools must not do this step by hand.

## One prompt per batch

The services chosen are split into batches of 5 by default, so 30 services make 6 prompts. Each batch is one `claude -p` prompt in a new session, run one after another, with no subagent per service. The model reads its instructions once per batch.

- The prompt asks for all the searches at once, in parallel, then all the response files together. A search is a model turn that resends the session so far, so fewer turns means less resent. One prompt limits what builds up in a batch. It does not remove it.
- A batch that stops is not resumed. The next `plan` requests only the services with no response, in a new session. No session ids are kept.
- The batch size stays 5 until the first real batch measures it. The small real test ran 3.
- One service's steps can leak into another in a batch. Each response cites its own sources, and `apply` checks them per service, so a leaked guide fails the source check or shows in Ken's review.

## Files

| File | Committed | Holds |
| --- | --- | --- |
| `.cache/catalog/candidates.toml` | No | Organizations found, message counts, domains, role addresses, and Ken's ticks. |
| `.cache/catalog/batch/<id>.request.json` | No | What the model may see. |
| `.cache/catalog/batch/<id>.response.json` | No | What the model returned. |
| `.cache/catalog/drafts/<id>.toml` | No | A guide that passed `apply`, waiting for Ken. Only `accept` moves it into the plugin. |
| `.cache/catalog/drafts/<id>.sources.json` | No | The draft's page hashes and the model's notes, until `accept` records them. |
| `plugins/uplink/data/services/<id>.toml` | Yes | The service file. Chunk 12b adds its sources and checked date, which the app shows. |
| `plugins/uplink/data/catalog-state.toml` | Yes | One entry per service, below. |

The state is a separate file because it holds what only the tool needs. It is not in the loader's file list, so it does not ship. Each page's hash sits here, next to the address it was taken from.

```toml
[service.netflix]
state = "reviewed"           # draft or reviewed
rules = 1                    # the request format and guide rules it was made under
flag = ""                    # the reason given to `flag`

[[service.netflix.source]]
address = "https://help.netflix.com/..."
hash = "9f2c41d07ab3e611"    # empty when the page could not be read
changed = true               # only when `check` saw a new hash, until a new guide replaces the entry
```

## Missing and outdated

| Reason | How it is found | What it costs |
| --- | --- | --- |
| No file | An approved candidate has no service file. | A model call |
| No guide | The file has no sections. 12 of today's 13 files. | A model call |
| Age | The service file's checked date is more than 12 months old. | A model call |
| Source page changed | `check` finds a new hash. A hit means look again, not that the guide is wrong. | A model call |
| Flagged | `flag` was run. | A model call |
| Rules changed | `rules` is below the tool's current number, when a guide rule changes. | A model call |
| New domain | An approved candidate names a domain or address the file lacks. | None. `apply` adds it directly. |

A page that has never been read has an empty hash, and only age and flags apply to that guide. A page that blocks the tool later keeps its last hash, so a change while it was blocked still shows.

For an outdated guide, the request carries the current sections and the reasons. The model may answer `"unchanged": true` with its sources. Then the sections stay as they were, and only the checked date, the sources, and the hashes change. This matters because a rewrite with the same meaning would change the sections' fingerprint and tell users "Our guide was updated" for nothing (GM-31). Sources sit outside the sections, so they do not change the fingerprint.

## What the model sees

The request is built from a fixed struct, so a new field cannot arrive by accident:

- the service name and its public domains
- the category list, for a new service
- the current sections and the outdated reasons, for a refresh
- the guide rules and the response shape

It never holds subjects, bodies, message counts, or anyone's address.

## Privacy gate

- `scan` writes candidates with every tick off. Nothing leaves the machine until Ken ticks a service.
- Personal-mail domains are left out, using the plugin's existing list.
- A service address is kept only if it is a role address, such as `noreply@`. An address with a per-person token, such as `bounce+a1b2@`, is always dropped.
- Message counts stay in the candidate list. They never reach the state file, the service file, or the model.
- Development and tests use only archives from `tools/testdata`. The real Takeout is opened only by Ken, and agents see only the services he ticked.

## Checks in `apply`

A response that fails stays in the queue with its reason, and the service's file is left as it was.

- It has the fields the loader accepts, and the category is a known one.
- Every section has a heading and either text or steps.
- Every link and source is `https` and answers, and every source has a label.
- At least one source is on a domain of the service, or the response says why not.
- The guide says how to change the sign-in email, or the response says the service has no such setting, or its notes say the sources do not cover it.
- Writing the TOML and loading it with the plugin's own loader gives the same data.

## Plugin changes

- A small public function exposes the plugin's sender grouping to the tool. Today it is crate-private.

## Order

1. **Small real test.** Passed on 2026-11-02. See the result below.
2. **State and status.** Built 2026-11-03.
3. **Scan.** Built 2026-11-03.
4. **Plan and apply.** Built 2026-11-03.
5. **Skill.** `catalog-guides` and the first real batch, 2026-11-03. The review then took file tools away from the model.
6. **Freshness.** `check` is built and tested on a local page server. A run on a Takeout waits for Ken.
7. **TUI.** Built 2026-11-03, over the finished commands, with no logic of its own. Its tabs are numbered in the order of a run, and a line says what to do next. Number keys jump to a tab, page keys and Home and End move through whatever holds the keys, `/` filters a list, `l` opens the whole log, and `?` lists the keys. Every list and page of text has a scroll bar, and the mouse wheel moves what it is over. Review shows a draft as a person reads it, with the model's notes. Enter or the arrow keys move into a guide, and the box with the heavy line holds the keys. A service that failed says why on its row, and `x` drops its response so the next plan asks again. Accept all asks first.

## Small real test

Run on 2026-11-02 with Sonnet through `claude -p`, on Netflix, Chase, and GitHub, from a folder outside the repo, so no project rules or skill loaded. Costs are list prices, counted by the command. The model read pages through a tool that summarizes them.

| Run | Turns | Cost | Cost per service | Time |
| --- | --- | --- | --- | --- |
| One prompt, 3 services | 13 | $0.29 | $0.10 | 51 s |
| One prompt each, 3 prompts | 23 | $0.48 | $0.16 | 127 s |

- **One prompt cost 39% less**, even though it ran first and paid to fill the cache that the later runs read.
- **Headless works.** Every run searched, read pages, and wrote valid JSON with no one at the keyboard.
- **Steps were right.** Checked against each cited page by hand. No steps leaked between services.
- **Solo guides had more in them.** They had up to 4 sections and 4 sources, where the batch had 2 or 3 sections and 1 or 2 sources. The batch had no unsupported sentence.
- **Review still matters.** The solo Chase guide said changing the alert email does not change the main email. The page treats them separately but does not say that. The rule against going beyond a source lowers this and does not end it.
- **Chase leaves a real gap.** No read page says how to change the sign-in username. Both runs said so in their notes, so `apply` now accepts that.
- **Links go to help pages, not the setting.** Both Netflix runs named `netflix.com/email` and linked the help page, because the rules allow only pages they read. That is the safe side, and Ken can change a link in review.
- **Hashes look usable.** All 8 cited pages, Chase's too, answered plain `curl` with 200, and their text hashes matched on a second fetch seconds later. This does not show that they hold over weeks.

Not measured here: how long a hash stays stable.

## First real batch

Run on 2026-11-03 with Sonnet through `claude -p`, using the `catalog-guides` skill inside the repo, on Amazon, Chase, Etsy, Facebook, and GitHub.

| Services | Turns | Cost | Time | Drafts |
| --- | --- | --- | --- | --- |
| 5 | 25 | $0.39 | 59 s | 4 |

- **It held to the rules.** Amazon's help page answered 503 twice, so the model wrote no guide and said so. `plan` asks for it again.
- **All 4 responses passed `apply`** on real https pages, and no plugin file changed.
- **Each guide cites one page.** That is less than the 1 or 2 in the small test, and no draft states that it changes the sign-in email, as the pages say contact or primary email. Chase, Facebook, and GitHub say `not-in-sources`.
- **The batch size stays 5.** At about $0.08 per service it costs less than the small test's batch.

A second run, on Amazon, The New York Times, and PayPal with web tools only, took 67 s. Many help sites refuse a tool, so the instructions now try up to 4 pages for a service before leaving it out, and the log shows why it was left out. PayPal and the Times gave drafts. Amazon's pages answered 503 both days, so it stays missing.

## Haiku trial

Run on 2026-11-03 with `prompt.md` as the whole system prompt, on Chase, Etsy, Facebook, GitHub, and PayPal. All five were reviewed guides, flagged in a copy of the repo, so each request held the current sections and could answer `unchanged`. Both models ran the same batch.

| Model | Turns | Cost | Time | Drafts | Unchanged |
| --- | --- | --- | --- | --- | --- |
| Haiku | 20 | $0.09 | 77 s | 4 | 2 |
| Sonnet | 17 | $0.20 | 49 s | 4 | 4 |

- **Both held to the rules.** Each left PayPal out after its pages answered 403, said which pages failed, and passed `apply` for the other 4.
- **Haiku rewrote two guides that still matched.** For Chase it dropped a "Sign in" step and cited two addresses for the same alerts page. For Etsy it reworded the steps and dropped the PayPal note. Each rewrite is another guide for Ken to read.
- **Sonnet changed only cited addresses.** It kept all 4 guides, updating Chase's and Etsy's sources to the pages it read.
- **Haiku cost 55% less but wrote 3 times the output,** 12,062 tokens against 3,714. Sonnet's run also used Haiku, to read pages.
- **The session saved nothing.** No folder appeared in `~/.claude/projects`.

Not measured: Haiku on a service with no guide yet.

## Guide tasks

Built in chunk 34b (D-GM-059, GM-16 and GM-34). A response keeps its top-level sections, sources, and `sign_in_email` as the Change email task, and adds:

- **`other_tasks`**: Other emails, Unsubscribe, and Delete account, once each. Each is `covered` with its own sections and sources, `not-in-sources` with none, or `unchanged` against the request's `current_tasks`. A covered task passes the Change email checks: sections, sources on the service's domains or a reason, and every page answering.
- **`suggested`**: `change-email`, `unsubscribe`, or `none`. A guide naming another task is refused by the response shape, and the app falls back to the category for `none`.
- **`help`**: the service's help page, on its domains, shown on a task not covered.
- **The category from the mail kinds.** `scan` keeps each candidate's kinds, labels such as `receipt`, never subjects. A new service whose kinds settle a category under GM-14's rule gets it in the request, with no list, and a response that names another is refused. A candidate from a scan before chunk 34b has no kinds, so the model picks, until Ken scans again (D-GM-057).
- **Rules 2.** The change raised `rules`, so every reviewed guide is outdated once and asked again.

## Task batch

Run on 2026-11-07 with Sonnet through `claude -p`, on Chase, GitHub, and PayPal, after rules 2.

| Services | Time | Answered | Passed `apply` |
| --- | --- | --- | --- |
| 3 | 60 s | 2 | 1 |

- **Four tasks fit in one batch.** GitHub covered all four, each with its own sources, and passed. It named Unsubscribe as suggested, which Ken judges in review.
- **Gaps are honest.** Chase covered Change email and Other emails, the alert addresses, and said Unsubscribe and Delete account were not in its sources. It named no suggestion, so the app falls back to Finance, Change email.
- **The redirect rule held.** Chase failed `apply` on a link that redirects to another host, and stays in the queue.
- **PayPal** answered 403 again, so the model left it out.

## Thinking-off trial

Run on 2026-11-07 with Sonnet through `claude -p`, on GitHub and Chase, as the model step runs it. Both runs used the same requests, from the guides before rules 2, and ran at the same time. One run each.

| Thinking | Time | Cost | Sonnet output | Guides kept unchanged |
| --- | --- | --- | --- | --- |
| On, the default | 59 s | $0.135 | 3,013 tokens | 2 of 2 |
| Off, `MAX_THINKING_TOKENS=0` | 51 s | $0.118 | 4,195 tokens | 0 of 2 |

- **Off saved 8 seconds and 2 cents a batch.** That is within what one run to the next can vary, and most of the time is page reads.
- **Off rewrote both guides that still matched.** For GitHub it dropped the "click Add" step. For Chase it swapped the alerts page for two older pages and wrote a new section. Each rewrite is another guide for Ken to read, as Haiku's were.
- **The four tasks came back the same** either way, as did the suggestion, Change email for both.
- The tool keeps thinking on.

## Rendering trial

Run on 2026-11-07, with no model: headless Chromium loaded 12 help pages, waited for scripts, and read the visible text of the main part of each page. It tests the pipeline Ken proposed the same day: the model finds the page links, our Chromium renders the pages, and the model writes every guide in one turn with no tools, from the pages' text, with a screenshot only for a page with almost no text.

| Page | Loaded | Text, in tokens |
| --- | --- | --- |
| Chase alerts, and a Chase link that redirects | Yes, at its final address | 286, 202 |
| GitHub, Netflix, Etsy, Facebook, LinkedIn | Yes | 231 to 597 |
| Amazon help home, Spotify change email | Yes, with menus around the article | 1,258, 1,906 |
| Zendesk help home | Yes | 327 |
| ZipRecruiter | Only after 9 seconds of scripts | 89 |
| PayPal, two pages | No: a blank page, as for the model's own fetch | 0 |

- **11 of 12 load,** in 3 to 7 seconds, and the redirect is followed, so a cited address is the one that loaded.
- **Pages are small.** Most are under 600 tokens, against the 1,700 a screenshot of one screen takes.
- **A fixed wait is not enough.** A page that builds itself late needs reading until its text stops changing.
- **PayPal blocks a headless browser too.** Such a service is left out with the reason, as now.
- **The cost goes down.** Today a guide costs about $0.07, of which 39% is the model's own page reads and much of the rest is resending the session over 11 turns. One turn with about 2,500 tokens of page text a service would cost about $0.02 to write, plus the search for its links. Not yet measured.

## Pipeline trial

Run on 2026-11-07 with Sonnet through `claude -p`, on GitHub, Netflix, Etsy, Facebook, and LinkedIn, as new guides. Step 1 found the links, our Chromium rendered them, and step 3 wrote the guides from the pages' text in one turn, with no tools.

| Step | Turns | Time | Cost | Per service |
| --- | --- | --- | --- | --- |
| 1. Find links, web search only | 18 | 21 s | $0.34 | $0.067 |
| 2. Render 13 pages | none | 35 s | none | none |
| 3. Write from 10,000 tokens of text | 1 | 44 s | $0.16 | $0.031 |

- **Writing from text works.** Every step comes from a page, each task cites only its pages, and the gaps are honest: Facebook's unsubscribe and delete, LinkedIn's unsubscribe, Netflix's delete. The model noticed that two GitHub pages were for an old Enterprise Server.
- **Finding links is the expensive step, and the weak one.** Search runs through Haiku, which read 234,500 tokens for 17 searches, and the model took 18 turns although the prompt asked for one. It found no Facebook page and gave LinkedIn pages from its billing and Learning help.
- **About 4,400 of the 7,376 tokens written in step 3 were thinking.** Thinking off rewrote matching guides in the thinking-off trial, but a refresh whose pages have the same hash no longer reaches the model.
- **GitHub, a Work service, was again suggested Unsubscribe.**

## Crawl trial

Run on 2026-11-07 on the same five services, after the pipeline trial. Step 1 changed: our Chromium found each help home (`help.`, `support.`, `/help`, `docs.`), typed each task into the site's own search box, and kept every link on the service's domains. A model with no tools then picked one link per task.

| Step | Time | Cost | Per service |
| --- | --- | --- | --- |
| 1a. Crawl 5 help homes and 20 searches | 98 s | none | none |
| 1b. Pick from 521 links, Haiku, thinking off | 33 s | $0.015 | $0.003 |
| 1b. The same, Sonnet | 16 s | $0.24 | $0.047 |
| 3. Write from 16 pages, Sonnet, thinking off | 64 s | $0.22 | $0.043 |

- **The crawl found better pages than web search.** All five help homes and all 20 searches worked. The guides cover 19 of 20 tasks, against 15 from the search links, and Netflix's closing is the only gap.
- **Haiku picked what Sonnet picked**, for a sixteenth of the price.
- **Thinking off wrote the same guides as thinking on**, on the pipeline trial's pages: the same coverage and suggestions, the steps nearly word for word, for $0.086 against $0.156.
- **Addresses are 30% of the reply.** Sources and links name pages the tool loaded, so they can be page numbers the tool fills in.
- **Links carry tracking.** Search results add parameters such as `hcppcid` and `search_session_id`, and Etsy's go through a redirect. The canonical address, or the address with those parameters taken out, names the page once.
- **The model suggested Unsubscribe for all five**, including GitHub, a Work service.

## Pipeline run, and dropped

Run on 2026-11-07 on 20 queued services of every category, after the pipeline was built from the trials: the browser found each help site from its homepage, Haiku picked the links, the browser rendered them, and Sonnet wrote the guides.

- **It took 503 seconds for 20 services,** about 25 seconds a service, so all 626 would take more than 4 hours.
- **Only 2 of 20 gave a guide.** 7 had no help site the homepage or the usual addresses led to, and the picker found no article among the rest of the links, Etsy's 144 included.
- **Ken dropped it the same day** for an approach that does less: categories first, the most important services first, and one full guide per service for the task its category suggests. The trials' findings still hold: thinking off halves the writing, and the model's own web search is the dearest step.

## Tests that matter

- A second `plan` with nothing changed writes no requests.
- After a batch stops, `plan` requests only the services with no response.
- A run touches only the files of the services in its batch.
- `"unchanged": true` leaves the sections and their fingerprint as they were.
- A new domain changes the file's domains and does not make a request.
- A request made from a synthetic archive holds no subject, body, count, or `.example` person address.
- A token address and a personal domain never reach a candidate.
- A response with a bad link, an unknown category, or an extra field changes no file.
- A blocked page gives an empty hash, not an outdated flag.
- Each command gives the same result with and without `--json`, and none waits for input with no terminal.
- A TUI action and its command leave the same files, checked by driving the TUI's state with fixed keys.

## Later

Not in this plan: a community catalog, a signed content pack, any view of this state in the app, and guides for other plugins. A second plugin would first show which parts of the tool can be shared.
