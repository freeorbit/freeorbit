# Hot paths

Where Freeorbit spends its time, how large its data gets, and what each path may cost. A performance review starts here. The rules that follow from it are the `PERF-` rules in [code-standards.md](../workflow/code-standards.md).

Drafted 2026-11-17 with kit v0.89.0, from the [app architecture](architecture.md), the [Uplink](../plugins/uplink/architecture.md) and [Downlink](../plugins/downlink/architecture.md) architecture, and the size profiles in each plugin's test-data crate. A budget is measured where its row says so (D-APP-079), on the data folder's own disk: a temporary folder in RAM makes every sync free. A figure marked (guess) has no profile behind it.

## Budgets

What the person waits for, and the most it may take on a mid-range laptop from the last five years, with the mailbox on its own disk.

| What | Budget | How it is measured |
| --- | --- | --- |
| Launch to the first screen | 2 s | Not measured yet |
| Opening a page, a tab, or a service | 200 ms | The checklist's reply on DS-GM-29 large, 51 rows (`time_the_scan_status`, PERF-005):<br>• 627 KB before 37m3, 19 KB after, built in 3 ms<br>• An idle page reads nothing: it refetches on a change event (D-APP-081) |
| A tick, status change, or edit in a list showing | 100 ms | Not measured yet |
| Reading a Takeout archive | Bound by the disk: about one pass over the file, with progress at least every second | `d27-huge`, 250,000 messages in 10 parts: 0.6 s on ext4 (37m1, `time_a_paused_read`) |
| The scan | Bound by the disk, like the read, with progress at least every second | Progress writes: one a message, about 5 ms each on ext4, before 37m1<br>• At most four a second after (PERF-003)<br>• Before CH-56, each 5 s save at 100,000 (`MAX_DISTINCT`): 3.4 s in debug<br>• After, a save writes only what changed since the last (PERF-086)<br>• Release optimizations, ext4 (`time_a_save_at_the_cap`): 1,000 changed, 13 ms<br>• 10,000 changed, 133 ms; all 100,000, 1.4 s |
| A copy or a save | Bound by the network or the disk, with a checkpoint at least every 64 messages | Not measured yet |
| Pause, turn off, or quit while a job runs | 1 s to the next checkpoint | A Takeout read paused at 97% of `d27-huge`, 1,497 domains to save, on ext4<br>• 7,540 ms before 37m1, 17 ms after: one transaction (PERF-002)<br>• A scan's pause: one save of what changed in the last 5 s (PERF-086)<br>• About 13 µs an organization at 100,000: past 1 s only over 75,000 |
| Reading a password export | 1 s for 10,000 entries, the step open while it reads (D-PW-023) | Not measured yet |
| Waiting on a database lock | 1 s, then the statement fails, so a wait never outlasts a pause (PERF-054) | Not measured: one connection a file today |
| An assistant reply starting to stream | The model's own first token, with nothing of ours added past 100 ms | Not measured yet |
| An update check (Check now) | 10 s for each address, then the next, so at most 20 s with freeorbit.org hung (STD-022) | Not measured: the timeout is set in `commands/update.rs`, `CHECK_TIMEOUT` |
| Installing an update, with every job paused | Bound by the network, but given up:<br>• after 60 s with no bytes arriving (PERF-092)<br>• past 512 MB, came or declared (SEC-120)<br>• The install's check and write run on the blocking pool (PERF-094) | `a_stalled_download_is_given_up_and_a_moving_one_is_not`; the limits are `STALL_LIMIT` and `MAX_DOWNLOAD` in `commands/update.rs` |
| freeorbit.org's home page, first view | The hero and its poster within 2 s on a 10 Mbit/s line:<br>• The page and poster under 400 KB before the visitor scrolls (STD-023)<br>• The hero loop after them, under 1 MB (D-APP-140) | The CH-51 build, about 250 KB before the loop:<br>• HTML 44 KB, CSS 21 KB, the script inlined<br>• Two Latin Noto Sans files, 13 KB each<br>• The poster as WebP, about 23 KB<br>• The hero loop once it plays, 870 KB<br>• The explainer, 6 MB, only when played |

## How large the data gets

Each kind of data that grows with use, how much a typical person has, and the most the product must handle. The figures are the test-data size profiles.

| Data | Typical | Largest it must handle |
| --- | --- | --- |
| Messages in a mailbox | 20,000 (guess) | 250,000, in a Takeout of 10 parts (`d27-huge`) |
| One mbox file | 2 GB (guess) | Past 4.5 GB, in Zip64 (`d27-zip64`) |
| One message | 100 KB (guess) | Any size: a save copies it in pieces and holds only its headers |
| Messages from one organization | 200 (guess) | 20,000 (`d29-large`) |
| Services on the checklist | 180 (`d23-typical`) | 600 (`d23-large`) |
| Organizations a scan stores, shown and hidden | 2,000 (guess) | 100,000, the scan's cap (`MAX_DISTINCT`) |
| User labels | 30 (`d32-typical`) | 120 (`d32-large`) |
| Contacts | 400 (`d27-typical`) | 5,000 (guess) |
| Downlink companies and requests | 60 and 90 (`medium`) | 500 and 1,200, with about 10,000 events (`large`) |
| Downlink company list | 300 | 5,000 (`large`) |
| Crosslink entries in one export | 300 (guess) | 100,000 rows or 32 MB, the reader's cap (D-PW-023) |
| Crosslink sources | 6 (guess) | 50: every browser profile, phone, and authenticator one person holds (guess) |
| Crosslink sites and usernames | 300 sites (guess) | 5,000 sites, 10,000 usernames (guess) |
| A Guides run | 10 services | Every service with domains on a 600-row checklist, 3 at a time |
| The shipping list, a developer build's | 20 services (guess) | 600, every checked found guide with Show them on (PERF-080) |
| A picture or clip on freeorbit.org | A shot at 600, 900, or 1200 px WebP, 8 to 40 KB; a clip about 150 KB; the hero loop under 1 MB | `pnpm media:capture` prints each clip's size and warns over 150 KB (STD-024). The largest in `media/`: a 1200 px shot, 41 KB as WebP, and `uplink-copying-light`, 140 KB |
| The README's hero loop, on the repo's GitHub page | Under 5 MB as an animated WebP, half GitHub's 10 MB limit (STD-025) | `media/hero-loop.webp`, about 4.7 MB at 1200 px, 10 frames a second, from a near-lossless copy (D-APP-163); `pnpm media:video` warns over 5 MB |

## Hot paths

Each path that runs often, on a lot of data, or while the person waits. The code reviewer walks every path a change touches.

| Path | Files | Runs | Data it touches | Budget | Rules |
| --- | --- | --- | --- | --- | --- |
| Takeout read | `plugins/uplink/backend/src/takeout/**`, `plugins/uplink/backend/src/mail/**` | Once per archive, while the person waits | Every message's headers, every contact and calendar | Reading the archive | PERF-LOOP, PERF-BOUND, PERF-ALLOC |
| Scan and grouping | `plugins/uplink/backend/src/services/scan/**`, `plugins/uplink/backend/src/services/store/**` | After the read, and from IMAP | Every distinct message's headers, grouped by organization | The scan | PERF-LOOP, PERF-BOUND, PERF-ALLOC |
| IMAP read | `plugins/uplink/backend/src/gmail_imap/**`, `plugins/uplink/backend/src/imap.rs` | Advanced mode, once per connect | Every folder and every message's summary | Reading the archive | PERF-LOOP, PERF-BOUND, PERF-IPC |
| Copy and save | `plugins/uplink/backend/src/moving/**` | Once per move, for hours on a large mailbox | Every message, byte for byte | A copy or a save | PERF-LOOP, PERF-BOUND, PERF-ALLOC |
| Job runner and checkpoints | `crates/core/src/jobs/**`, `crates/core/src/storage/**` | Every job, every checkpoint | Each plugin's SQLite file | Pause, turn off, or quit | PERF-BLOCK, PERF-LOOP |
| Checklist and its commands | `plugins/uplink/backend/src/services/checklist.rs`, `plugins/uplink/backend/src/services/store/**`, `plugins/uplink/backend/src/services/catalog/**`, `plugins/uplink/backend/src/services/placement/**`, `plugins/uplink/backend/src/services/importance.rs`, `plugins/uplink/ui/src/pages/accounts/**` | Every open of Accounts, every tick | Up to 600 rows, each scored on the read with one company's parts folded in, and the shipped catalog; Tell's 5,000 contacts, drawn only in view (D-DS-138) | Opening a page; a tick showing | PERF-IPC, PERF-RENDER, PERF-LOOP |
| Guides tab lists and runs | `plugins/uplink/backend/src/services/guides/**`, `plugins/uplink/backend/src/services/guide_store/**`, `crates/core/src/ai/claude/**` | Each open of the tab; each run | The checklist, the catalog, `found_guide`; web tasks 3 at a time | Opening a page | PERF-LOOP, PERF-BOUND, PERF-IPC |
| Downlink requests and overview | `plugins/downlink/backend/src/requests/**`, `plugins/downlink/backend/src/dates.rs`, `plugins/downlink/ui/src/pages/**` | Every open; late is worked out on each read | Up to 1,200 requests and 10,000 events | Opening a page | PERF-LOOP, PERF-IPC, PERF-RENDER |
| Downlink company search | `plugins/downlink/backend/src/companies/**` | Each keystroke in Add a company | A list of up to 5,000 | A tick showing | PERF-LOOP, PERF-ALLOC |
| Crosslink export read | `plugins/crosslink/backend/src/export/**` | Once per bring-in, while the person waits | Every row of each picked file, in memory | Reading a password export | PERF-LOOP, PERF-BOUND, PERF-ALLOC |
| Crosslink overview and Strengthen list | `plugins/crosslink/backend/src/overview/**`, `plugins/crosslink/backend/src/sources/**`, `plugins/crosslink/backend/src/sites/**`, `plugins/crosslink/ui/src/pages/overview/**`, `plugins/crosslink/ui/src/pages/prepare/**`, `plugins/crosslink/ui/src/pages/sites/**` | Every open; order and gates worked out on each read | Up to 5,000 sites with their logins, groups, and tasks | Opening a page; a tick showing | PERF-IPC, PERF-RENDER, PERF-LOOP |
| Startup | `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/main.tsx`, `apps/desktop/src/shell/**`, `crates/core/src/plugin_host/**` | Every launch | Migrations, the catalog, the journey place | Launch to the first screen | PERF-START, PERF-BLOCK |
| Assistant chat stream | `crates/core/src/ai/chat.rs`, `crates/core/src/ai/stream.rs`, `apps/desktop/src/shell/assistant/**` | Each question | The reply as it streams | An assistant reply | PERF-BLOCK, PERF-RENDER |
| Update check and install | `apps/desktop/src-tauri/src/commands/update.rs` | At launch when allowed, and on Check now; the install on Install | One small feed, from freeorbit.org then GitHub; then the app's installer, every job paused | An update check; installing an update | PERF-BOUND |
| freeorbit.org | `site/**`, `media/**` | Each visit to the site | The pages, the Latin font files, and the shots and clips from `media/` | freeorbit.org's home page | PERF-MEDIA |

## Known costs

Each cost accepted for now, with why and what would remove it. A cost listed here is not a finding unless it has grown.

- **Guides tab lists are not cached.** Find new, Check existing, and Review are queries run on each open, so a new scan or an added service shows at once. A cache would remove it if a 600-row open breaks its budget.
- **The copy's count skips the report throttle.** "N copied" changes at each 32-message checkpoint, so that write is not held to four a second (PERF-033). It is one small write beside the checkpoint's commit and IMAP round trips; keeping the title as the throttle's phase would remove it if a fast server shows it.
- **Prepare's status lists the chosen files' folders on each refetch.** The offered files are found fresh, so a part downloaded beside them shows at once (PERF-048). 2.6 ms a status with a 5,000-entry folder in a debug build, 2026-11-21 (`time_prepare_status_in_a_big_folder`); a slow network mount is not measured. Caching the list until files are added or removed would remove it.
- **Downlink works out late on each read.** It is never stored, so the history and the status cannot disagree (DR-01, DR-09). An index on the events would remove it if 10,000 events break the budget.
- **The startup script is one 847 KB file, 245 KB gzipped, with unused woff fonts beside it** (PERF-010, PERF-083). Measured 2026-12-02 with `vite preview` in headless Chromium, five cold loads: 11 ms of script and ready at 55 ms, against 2 s; the webview fetches only the woff2 faces. Lazy routes would remove it if startup nears its budget.
- **Gmail sign-in, Recount, and the copy send one STATUS per folder** (PERF-046). One round trip a label, so an account with many labels waits longer at Connect; Gmail offers LIST-STATUS, one call for all, but GreenMail cannot run it here. Using it when offered would remove it, once the owner's real-provider check (Q-047) shows the cost.
- **Each chat read sends the whole conversation** (PERF-013). Clone and JSON take 7.9 ms at 146 KB in a debug build, up to 20 reads a second while a reply streams. Sending only new lines would remove it if long chats break the reply budget.
- **Downlink Export rebuilds each request's view** (PERF-020). 0.55 s for 1,200 requests and 87 ms for one company, debug, once per click, off the main thread. Building views from the loaded rows would remove it.
- **Downlink's request list walks every row twice on each open** (PERF-070). A Set of ids and a fresh groups map over 1,200 rows per render, within budget; memoizing both on the rows would remove it.
- **Accounts compares each read as JSON** (PERF-037). 7.3 ms at 600 services, up to twice a second, to skip redrawing an unchanged checklist. A version from the backend would remove it if the checklist grows.
