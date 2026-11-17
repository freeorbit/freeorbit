# Downlink architecture

Step 3 for Downlink. It says how the plugin is built on the app's plugin API, what it stores, how it works out a due date, and where its shipped data comes from. The app's side is in [the app architecture](../../app/architecture.md), and the folder rules in [project structure](../../app/project-structure.md). The stories are in [user-stories.md](user-stories.md). Agreed choices are in [decisions](../../log/decisions/).

Downlink copies Uplink's shape. It needs no account, no network host, and no background job. Everything it does is local reads and writes to its own SQLite file, the shipped data, and links the user opens.

## Shape

```text
plugins/downlink/
  manifest.toml
  backend/src/
    lib.rs          The plugin trait, migrations, instructions
    shell.rs        What the app's commands call
    dates.rs        Calendar dates and the deadline rule
    laws.rs         Reads data/laws/, picks a law by country
    companies.rs    Reads data/companies.toml, search and match
    requests/       Companies, requests, events, letters, checks
    export.rs       The record as CSV (DR-16)
    remove.rs       Removing a request or a company (DR-17)
    handover.rs     Receives services from Uplink (DR-05)
    assistant.rs    The three AI tools, AI on only
  ui/src/pages/
    Overview.tsx
    prepare/        Where you live, Companies, Add a company
    requests/       The Requests page and its stages
  data/
    laws/gdpr.toml
    laws/uk-gdpr.toml
    companies.toml
    assistant.md
```

- **Registration.** The backend is listed in `apps/desktop/src-tauri/src/lib.rs` and the UI in `apps/desktop/src/plugins.ts`. Commands are in `src-tauri/src/commands/downlink/`, one file per part, named `downlink_*`.
- **Test data.** `plugins/downlink/tools/testdata` is Downlink's test-data crate, listed in the tool's `test_data_plugins()`, as the project structure asks (D-APP-075).

## Manifest

- Id `downlink`, story prefix `DR`.
- No accounts and no hosts. Opening a company's web form, a regulator's page, or a mail draft hands the address to the system, as Uplink's guide links do.
- Storage lines, in plain words: where you live, the companies on your list and their contacts, your name and the account you use with each, and each request with its letters, dates, statuses, and notes.
- Receives a hand-over of `services` (name and domains) from Uplink (APP-37).
- AI actions: read a reply, answer about your rights, reword a letter. Inert while AI is off.

## Storage

One SQLite file, with numbered migrations like Uplink's.

| Table | Holds |
| --- | --- |
| `residence` | One row: the country code, or a country not covered |
| `company` | Name, email, web form, postal address, where it came from (list, own, Uplink), the list entry's slug and check date, domains, the user's reference number |
| `company_detail` | The user's name and the address or account they use with that company (DR-07) |
| `request` | Company, the rights asked, the correction text, the law id and the country it was made under, the letter as sent, the way it was sent |
| `request_event` | One row per status change: the status, its date, a note, and any value it carries (new due date, the reason, the ticks of a part answer) |
| `follow_up` | A reminder or a complaint: its letter as sent, its date, the regulator's reference |
| `check_later` | The check date after an erasure (DR-15) |
| `handover` | When services came from Uplink, and how many (DR-05) |

- **Status is the last event.** The current status of a request is its last `request_event`, so the history and the status cannot disagree. Reopen (DR-14) adds an event with the status before the close.
- **Late is never stored.** It is worked out from the events and today's date each time the overview or a request is read (DR-01, DR-09).
- **What it keeps.** No reply text, no file a company sent, and no ID document. The pasted text for DR-18 lives only in the assistant's memory.
- **Remove** (DR-17) deletes the company or request rows and their events, letters, and checks in one transaction. A company's only request takes the company with it. Core opens every database with `secure_delete` on, and the remove empties the write-ahead log after, so removed text is not left in the file.

## Dates and deadlines

- **Dates are calendar dates.** Every date is stored as `YYYY-MM-DD`, with no time and no zone. `dates.rs` adds months and days and finds the weekday, with its own small tested functions. It needs no date library.
- **Today comes from the UI.** The page passes the user's local date with each read that depends on it. Tests pass a fixed date, so a test never depends on the clock.
- **The month rule** (D-DR-029). Day one is the day the company got the request. The due date is the same day number in the next month, or that month's last day. A Saturday or Sunday moves to Monday. Public holidays are not counted, and the rule in words says a holiday can add a day.
- **Receipt.** Email and web form: the day sent, unless the user changes it. Post: the day the user enters, or the sent date plus the law file's `post_days`, marked as a guess.
- **ID check** (DR-11). The deadline pauses on the day the company asked. It starts again from the day the proof went, by the law file's `id_rule`.
- **Extension** (DR-10). The company's date is kept in the event. The due date is the earlier of that date and the law's cap, the original start plus `extension_months` more months by the same rule.
- **A changed sent date** (DR-08) works the due date out again, because the due date is never stored, only the dates it comes from.
- **A request sent under one law** keeps its law id, so a later change of where the user lives (DR-02) does not move it.

## Law data

One TOML file per law in `data/laws/`, compiled in by `build.rs`, as Uplink's catalog is.

- **Rules.** The countries it covers, the deadline rule in words, `months`, `extension_months`, `post_days`, `id_rule`, and the date the file was checked.
- **Regulators.** One per country, with name, complaint page, and postal address. Datarequests.org keeps a list of supervisory authorities in the same CC0 repository, which the legal reading can start from.
- **Rights.** For each of access, erasure, objection, and correction: the one-line gets and does-not-get (DR-06), the article, and what a full answer contains (DR-10).
- **Letters.** The request, the reminder, the reply to an ID check that goes too far, and the complaint, as text with named blanks such as `{company}`, `{sent_date}`, `{due_date}`, `{name}`, `{account}`, `{reference}`, and one part per right. The plugin fills them. It has no template language.
- **Required lines.** Each right names the phrases a letter for it must keep. DR-20 checks a reworded letter against them, and DR-07 marks a blank the user was asked to fill.
- **A country not covered** maps to no law. Its requests have no due date, no late, and no complaint (DR-02).
  - Their letter and reminder come from `data/plain.toml`, which names no law, article, or due date. The reminder is offered once the letter is sent, and never suggested (DR-07, D-DR-062).
- **A move.** Changing where I live re-points every unsent request at the new law, or at none, in one transaction with the change. A sent request keeps its own law.
  - An unedited letter is composed from the template each time it is read, so it follows the move with nothing stored.
  - An edited one keeps its text. `request.moved_from` holds the law it was written under, for the note to check it, until the letter is saved, the template is used, or I move back under that law (DR-02).

## Company list

`data/companies.toml` is written by an importer in `plugins/downlink/tools/companies`, a Rust crate like Uplink's catalog tool. It is not part of the app.

- **Input.** The `companies/` folder of [datenanfragen/data](https://github.com/datenanfragen/data), CC0 1.0. It held 3,069 records on 2026-11-04.
- **What it keeps.** Name, slug, email, web form, postal address, web address, the names in `runs`, the countries it is relevant to, and the record's quality. A record relevant to no covered country, and not to `all`, is noted as one the law may not reach (DR-03).
- **Provenance.** The file names the source commit and the import date. Each entry's check date is that import date. The About text credits datarequests.org.
- **Review.** A person spot-checks the output before it ships, as with the Uplink catalog.
- **Running it.** Download the repository at a commit into a folder, then `cargo run -p freeorbit-companies -- --from <folder> --commit <sha> --date <YYYY-MM-DD>`. It leaves out churches and schools (D-DR-024).
- **Search** (DR-03) is in memory, by name and by `runs`, ignoring case and accents.
- **Match** (DR-05) is by the registrable domain of the web address against a service's domains, then by name. It uses the `psl` crate Uplink already uses.
- **Updates.** A newer list arrives with the app (APP-05). A request already sent keeps the contact it was sent to, because the request stores the letter and the address.

## Sending, without sending

The plugin never sends anything (DR-08).

- **Copy** puts the letter on the clipboard from the UI.
- **Open as a draft** opens a `mailto:` address with the company's email, a subject, and the letter as the body.
  - The app's opener allows only `http` and `https` today, so this needs `mailto` added to the capability. The plugin UI checks the scheme too.
  - A letter too long for a `mailto:` address opens with the subject only, and says to paste the letter, which Copy has already put on the clipboard.
- **Open the form** opens the company's or the regulator's `https` address.
- **Save the letter** writes a text file to a save target the user picks, as Uplink's export does.
- **Mark sent** stores the date and the letter as it was then.

## Hand-over from Uplink

APP-37 is the app's piece. GM-33 sends and DR-05 receives. All three are built in one chunk (D-DR-028).

- **Declared.** A manifest declares what it `hands_over` and `takes`: a kind, here `services`, and its fields, here `name` and `domains`. A `takes` entry may name the plugins it takes from, here `uplink`.
- **Pair rule.** Core offers and allows a hand-over only when the sender hands the kind over, the receiver takes it from that sender, and they share a field. An update that adds either line is held until the user accepts it (APP-05).
- **Offer.** The sending plugin returns its items through a new plugin trait method. Core shows them in `app-handover`, item by item and field by field.
- **Pass.** On approval, the dialog sends back each ticked item with the fields it showed. Core asks the sender again and refuses if any item changed, drops any undeclared field, and gives the receiving plugin a copy through a second trait method, once. Neither plugin gets the other's context.
- **Receive.** Downlink adds each new service as a company, matched against the list, and records the hand-over. A service already on the list is not added twice.

The two trait methods and the manifest lines are new in `crates/plugin-api` (D-ST-055). They are the shape a sandboxed format would keep.

## Overview

`downlink_overview(today)` returns the counts per block and status, what is late, what is due in seven days, the check dates that are due, and the suggested next step, in the order DR-01 sets. The UI draws it with the ui-kit's overview blocks.

## Export

DR-16 writes CSV to a save target: one line per request, with the company, the rights, the law, each date and status, the notes, and the letters as sent. It reuses Uplink's cell quoting, which guards against a cell a spreadsheet would run as a formula. The CSV writer is copied, not shared, until a third user needs it.

## Optional assistant

The helper's instructions are in `data/assistant.md`, and the three actions in `assistant.rs`. With AI off, no action is offered and no control shows. A subject is the request id and the page's day, `12/2026-05-14`; the rights action adds the step on screen, `12/wait/2026-05-14`.

- **Read a reply** (DR-18). "Is it complete?" beside What came. The topic is what was asked and DR-10's list for those rights. The pasted text goes in the question, kept only in the app's memory, and not stored. The answer changes no tick and no status.
- **About my rights** (DR-19). "Ask" on every step: in the due box on Wait, and under the step's help elsewhere. The topic is the law, its deadline rule, the step, and the request on screen, with two suggested prompts per step. Event notes and letters stay out.
- **Reword** (DR-20). Only an unsent letter under a law. The topic carries a fixed warning and rewrites: the panel's box sends the user's words to a one-off `assistant_draft`, which sees the letter and no conversation. The reworded letter shows above the user's own on the page, and nothing changes until Use this.
- **The reword check** (DR-20). `letter_check` reads a letter against the template's required lines: each chosen right's article number after "article", and the due date as the template writes it. The request view carries the same check for the letter in use, so the Send step warns while a line is missing, whoever changed it.

## What the plugin never does

- It never sends a letter, fills a web form, or logs in to a company's site.
- It never asks for, stores, or attaches an ID document.
- It never reads Uplink's data. It gets only what the user approved in a hand-over.
- It never decides whether a law reaches a company, and gives no legal advice.

## Still open

These stay in [open-questions.md](../../log/open-questions.md), with the reason:

- **Legal reading (Q-079).** The letters, the rules, the regulators, `post_days`, and `id_rule` are drafts until they are read against the law and the regulators' guidance.
- **Deadlines while the app is closed (Q-080).** Nothing tells the user, as the stories say. A calendar file is in the backlog.
