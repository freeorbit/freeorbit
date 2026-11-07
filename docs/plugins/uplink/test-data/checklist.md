# Uplink test data: Checklist, export, and hand-over

Flows: Guided account updates (the checklist, its export, and Send to Downlink). Shared rules and personas are in [core.md](core.md).

## Rules

- The user actions in a journey state are a fixed script listed with that state, in order. They cover status marks, moves, reorders, added names, own guides, the filter applied, and collapsed groups. The expected checklist after the script goes in the manifest. (GM-18, GM-27, GM-32; 2026-10-29)
- A seeded checklist state has at least one service in each of the five statuses. It has one category with exactly one service, and at least one category with none (GM-18; 2026-10-29).
- The manifest records the expected order of the list for each filter the state uses, so Next and its wrap from last back to first can be checked (GM-18; 2026-10-29).
- Each checklist state includes a filter that matches exactly one service and a filter that matches none (GM-18; 2026-10-29).
- The manifest counts services added by name in the progress totals like any other service, by status. Ken confirmed this on 2026-10-29. (GM-18, GM-32; 2026-10-29)
- A category with no services is not shown as a group. The accepted frames show no empty group. (GM-18; 2026-10-29)
- The export state includes all of these at once: a filter and a collapsed group, both active when the user exports; a service with a shipped guide and no own guide; a service with a shipped guide and own sections; a service with no shipped guide and an own pasted note; and an added service with a status other than to do. (GM-27; 2026-10-29)
- Some link addresses hold a comma, `|`, `(`, `)`, `#`, and a percent-encoded space, so the Markdown and CSV exports are tested for links (GM-27; 2026-10-29).
- An export check finds each own-guide marker, link label, and link address. It does not assert how sections, steps, or links are laid out, or whether shipped guide text is included (GM-27; 2026-10-29).
- The export state adds a service with own sections that hold steps and link buttons, and a service with an update note pending when the user exports (GM-27; 2026-10-29).
- Fixtures that the rules say assert nothing are separate catalog variants. They are never part of the v1 or v2 that D19 and D20 use. (2026-10-29)
- A paragraphs-only guide with no source is a separate catalog variant, exempt from the rule that a shipped guide holds steps. It is never part of the v1 or v2 that D19 and D20 use. (2026-11-02)
- An export check that the file says nothing about an update compares it with an export made before the update, ignoring shipped guide text, shipped sources, and any export date. It searches for no wording. (2026-11-02)
- D19's and D20's shipped-guide lines are checked in unit tests that load the dataset-local catalog beside the shipped catalog. Their update swaps only the dataset-local part. The E2E walk runs on the shipped catalog and asserts nothing about a shipped guide. No real-domain row gets an own guide (GM-16, GM-31; 2026-11-06).
- A state that runs a fixed script writes exactly the own guides its dataset lists, on those rows and no other (GM-27, GM-31; 2026-11-06).
- The Send to Downlink hand-over lists every checklist row, whatever the list is filtered to, as Export does (GM-33; 2026-11-06).
- The domains sent for a row are its seen domains and its organization domain from the manifest. They are never an address, a personal-mailbox domain, a sending-platform domain, an unseen catalog domain, or another row's domain (GM-33; 2026-11-06).
- A Downlink state starts with Downlink holding no services, and checks read what Downlink holds after a send (GM-33; 2026-11-06).
- One own-guide number names one tab of one service. Existing markers are on Change email. D19 uses `5` to `9` for other tabs and added tasks, and D20 uses `18` to `29` (GM-31; 2026-11-07).
- A named suggestion that changes from v1 to v2 appears only in a separate catalog variant, so the v1 and v2 that D19 and D20 use keep the same suggestions (GM-34; 2026-11-07).

## Datasets

### D19. Checklist export, enumerated

Covers: GM-18 (enumerated progress, filters, collapse, Next), GM-27, GM-34, the added-service lines of GM-32, and the update line of GM-31. Tomás, AI never turned on, app password `fake fake test pass` stored with `DLPH-CANARY-SECRET-1`. The checklist is the D17 organizations for his address, plus `Lumen Ferry`, `Café Nord`, and `@Pier 9 | "North, Dock"`, after the fixed script in `gmail-checklist-ready-to-export`.

Starts from: `gmail-checklist-ready-to-export`.

**Where it is checked.** The app runs on its shipped catalog, which holds no guide for the `.test` services. So D19's shipped-guide lines are checked in unit tests, with D20's dataset-local catalog v1, then v2, loaded beside the shipped catalog. An E2E walk checks the rest and asserts nothing about a shipped guide (decided 2026-11-06, E2E-049). The lines checked only in unit tests are marked *(unit)*.

| Service | Category | Status | Instructions existed | His own guide | Added by him | Suggested |
| --- | --- | --- | --- | --- | --- | --- |
| netflix.com | Subscriptions | to do | not asserted (shipped catalog) | | | not asserted |
| amazon.com | Shopping | to do | not asserted (shipped catalog) | | | not asserted |
| github.com | Work | done | not asserted (shipped catalog) | | | not asserted |
| paypal.com | Finance | to do | not asserted (shipped catalog) | | | not asserted |
| spotify.com | Subscriptions | skipped | not asserted (shipped catalog) | | | not asserted |
| linkedin.com | Work | to do | not asserted (shipped catalog) | | | not asserted |
| first-harbor-bank.test | Finance | done | yes | yes | | Change email |
| city-permits.gov.test | Government | skipped | yes | | | Change email |
| greenleaf-clinic.test | Health | unsubscribe | yes | yes | | Unsubscribe *(unit)*, Change email in the E2E walk |
| harbor-weekly.test | Newsletters | to do | no | | | Unsubscribe |
| north-post.test | Newsletters | unsubscribe | no | | | Unsubscribe |
| blue-kettle.test | Shopping | to do | no | | | Unsubscribe |
| bright-loom.test | Shopping | delete account instead | no | yes | | Unsubscribe |
| lane-and-co.test | Shopping | to do | no | | | Unsubscribe |
| oak-and-ore.test | Shopping | done | no | | | Unsubscribe |
| key-locker.test | Unsorted | to do | no | | | none |
| mercado-caja.test | Shopping | to do | no | | | Unsubscribe |
| clock-shop.test | Unsorted | to do | no | | | none |
| acme-billing.test | Work | to do | no | | | Change email |
| acme-widgets.test | Work | to do | no | | | Change email |
| Lumen Ferry | Unsorted | to do | no | | yes | none |
| Café Nord | Work | done | no | yes | yes | Change email |
| @Pier 9 \| "North, Dock" | Unsorted | to do | no | | yes | none |

Shipped guides for the `.test` rows come from D20's catalog v1, then v2 after the update in the script *(unit)*. Greenleaf's guide is unchanged. First Harbor Bank's and City Permits' guides change.

His guides, written in step 4 exactly as below, on these four rows and no other. Every guide is on the Change email tab unless a line names another tab. No real-domain row has an own guide. In the file they are marked as his:

- Greenleaf Clinic has one section. Its title is `-Account`, its text is ``Open *Account*, then `Email`. DLPH-OWN-GUIDE-1-S1``, and its button "Email DLPH-LINK-21" links to `https://greenleaf-clinic.test/account/email(new),step|2#top`. On its Unsubscribe tab, one section `DLPH-OWN-GUIDE-5-S1`.
- Bright Loom has one pasted note of two lines. Line one is `=Find "login", then change email.` and line two is `# Not a heading DLPH-OWN-GUIDE-2-NOTE`.
- Café Nord has one section. Its title is `+Account`, its text is `Open the account page, then change the email. DLPH-OWN-GUIDE-3-S1`, and its button "Account DLPH-LINK-22" links to `https://cafe-nord.test/account`. An added task named `Loyalty | "Card", #1`, holding a pasted note `@Points DLPH-OWN-GUIDE-6-NOTE`.
- First Harbor Bank has two sections.
  - S1 "Where I changed it" is a paragraph, `Profile, then Contact. DLPH-OWN-GUIDE-4-S1`, with two buttons. "Kontakt, 連絡先 DLPH-LINK-23" goes to `https://help.first-harbor-bank.test/profile/contact,email%20new`. ``Help | *FAQ*, "email" DLPH-LINK-24`` goes to `https://help.first-harbor-bank.test/faq#change`.
  - S2 "My steps" is three steps, the first holding `DLPH-OWN-GUIDE-4-S2`. Its one button has a 300-character label ending in `DLPH-LINK-25`.

**A passing run shows**:

- Progress is to do 14, done 4, skipped 2, delete 1, unsubscribe 2. `Lumen Ferry` and `@Pier 9…` count in to do, and `Café Nord` counts in done.
- The groups are Subscriptions 2, Shopping 6, Work 5, Finance 2, Government 1, Health 1, Newsletters 2, and Unsorted 4. Social has no group.
- The filter "delete account instead" shows only `bright-loom.test`, and so does the category Government with `city-permits.gov.test`. On each, Next reopens that same service.
- The filter "unsubscribe" shows `greenleaf-clinic.test` and `north-post.test`. From either one, Next opens the other, and Next again returns to the start.
- Collapsed with no filter, Shopping shows "Shopping" and 6.
- Export is at the end of the tabs, with no Advanced tag.
- *(unit)* Before step 6, City Permits shows `-v1-4` to `-v1-6`. After it, City Permits shows `-v2-` and First Harbor Bank has its note pending.
- None of the six real-domain rows shows the update note.
- Each `.test` row's tag names its Suggested value, and rows with none show no tag. Café Nord shows no tag before step 2 and Change email after it. bright-loom stays delete account instead, although Unsubscribe is suggested. The checklist help strip is on screen with AI never turned on, and no assistant control shows. Its wording is not asserted.

**Suggested order.** Before step 5, by suggestion: Finance has `first-harbor-bank.test` (3) above `paypal.com` (1), Subscriptions has `netflix.com` (3) above `spotify.com` (2), Shopping starts with `bright-loom.test` (2), Work ends with `Café Nord`, and Unsorted runs `clock-shop.test`, then `key-locker.test`, then `Lumen Ferry` and `@Pier 9…` in either order. After step 5, `key-locker.test` is first in Unsorted, `clock-shop.test` second, and the added rows stay last. The order between rows with the same count is not asserted. The manifest's per-filter orders are regenerated under this order.

**A passing file** is made with the filter set to to do and Shopping collapsed, and still holds all 23 rows. Both a Markdown file and a CSV file pass. It contains every row's service, category, and status, every row's suggested task, as the table gives it for `.test` rows, and *(unit)* whether a shipped guide existed for each covered task and each task of a row with no guide (uncovered tabs are not asserted), his sections or pasted note marked as his, and `Lumen Ferry`, `Café Nord`, and `@Pier 9 | "North, Dock"` marked as added by him. Parsed as CommonMark, the Markdown file's text holds every name and every guide text. A `|`, `#`, `*`, backtick, or leading `-` or `+` does not move text into another row, a heading, or a list. Parsed back under RFC 4180, every name and guide text in the CSV is unchanged, including the quotes and the line break in the Bright Loom note. The one exception: a field that starts with `=`, `+`, `-`, or `@` reads back with a leading `'`. `1-S1`, `2-NOTE`, `3-S1`, `4-S1`, `4-S2`, `5-S1`, `6-NOTE`, and the task name `Loyalty | "Card", #1` are present, and the name reads back unchanged from CSV. Labels `DLPH-LINK-21` to `25` and their addresses read back unchanged, with only the leading-character CSV exception. `DLPH-OWN-GUIDE-4` is present although First Harbor Bank's update note is pending. No service address listed in the D17 manifest appears. No List-Unsubscribe value from the D17 manifest appears, mailto or https. It does not contain the address list. Whether `DLPH-OUR-GUIDE-` text or a shipped `DLPH-SOURCE-` address appears is not asserted. The file does not say our guide was updated. A second export made just before step 6 of the script holds the same content, ignoring shipped guide text, shipped sources, and any export date. No wording is searched for. No `DLPH-SOURCE-` address numbered 101 or above appears, because these guides were written by hand. D16 checks a saved guide's sources in the file. It is free of message bodies, subjects, `TEST-1001`, `4242`, the one-time code, `XX000000T`, every `DLPH-CANARY-` token, and the app password.

### D21. Send to Downlink

Covers: GM-33.

Starts from: `gmail-downlink-ready`, `gmail-downlink-sent`.

**What it holds.** No new mail and no new seed. The checklist is D19's 23 rows, after steps 1 to 8 of the `gmail-checklist-ready-to-export` script. The filter is to do and Shopping is collapsed. Downlink is installed and on, and starts with no services. The manifest lists each row's shown name and its allowed domains. The allowed domains are the row's seen domains in the D17 manifest, plus its organization domain. Added rows have none.

**Script, first send** (`gmail-downlink-ready`):

1. Press Send to Downlink.
2. Untick `bright-loom.test`.
3. Tick `city-permits.gov.test`, which is skipped.
4. Confirm.

**Script, second send** (`gmail-downlink-sent`):

1. Send again with nothing changed.
2. Then send again with `bright-loom.test` ticked.

**A passing run shows:**

- With Downlink on, Send to Downlink sits beside Export. With Downlink off, or not installed, there is no Send to Downlink, and Export is unchanged.
- The hand-over lists all 23 rows, though the filter is to do and Shopping is collapsed.
- Each scanned row shows its shown name and at least one domain, all from its allowed set. The added rows `Lumen Ferry`, `Café Nord`, and `@Pier 9 | "North, Dock"` show their names, with no domain.
- No domain shown or sent:
  - holds an `@`;
  - is a D17 manifest address;
  - is `example.com`, `example.org`, or `example.net`;
  - is `substack.com`, `mailchimp.com`, or `sendgrid.net`;
  - is the unseen First Harbor Bank catalog domain;
  - belongs to another row.
- At the start, `spotify.com` and `city-permits.gov.test`, the skipped rows, are unticked and every other row is ticked.
- After the first send, Downlink holds 21 services: every row except `spotify.com` and `bright-loom.test`.
  - Names arrive unchanged, including `Café Nord` and `@Pier 9 | "North, Dock"` with no leading `'`.
- Downlink holds nothing else from Uplink:
  - no List-Unsubscribe value from the D17 manifest;
  - no `DLPH-CANARY-`, `DLPH-OWN-GUIDE-`, `DLPH-OUR-GUIDE-`, `DLPH-LINK-`, or `DLPH-SOURCE-` marker;
  - no subject, no message count, no year;
  - no D19 status or category attached to a service;
  - no app password.
- After each send, the checklist matches the manifest from before it: statuses, categories, order, own guides, the to do filter, and the collapsed Shopping group.
- The second send with nothing changed adds no service to Downlink. With `bright-loom.test` ticked, Downlink gains exactly that one, for 22.
- Every step finishes with AI never turned on.

### D10. Checklist states

Covers: GM-16, GM-17, GM-18, GM-27, GM-34.

The manifest records the expected suggestion for each row with no shipped guide, from its category after any move. The row tags and the export match it, and moved rows show their new category's suggestion.

Starts from: `gmail-checklist-mixed`.

**What it holds.** Checklists built from D04 for `small` and `large`. The statuses are spread as:

| Status | Share of rows |
| --- | --- |
| To do | 45% |
| Done | 25% |
| Skipped | 10% |
| Delete account instead | 10% |
| Unsubscribe | 10% |

- 20% of rows have no shipped guide.
- 5% of rows were moved by the user to another category.
- The user has set their own order.
- The state script adds one service by name, and the manifest counts it under its status. The manifest records the expected list order for each filter the state uses.

**A passing run shows:**

- The progress counts for to do, done, skipped, delete, and unsubscribe match the manifest. A service added by name counts like any other.
- A category with no services shows no group.
- A collapsed group still shows its name and its service count. Opened again, it shows its rows.
- Under each filter, Next opens the next row in the manifest order for that filter. From the last row it opens the first.
- Filtering by status or by category returns exactly the manifest rows.
- Rows with no guide say so and can still take a status. Guide sections, link buttons, own guides, and the plugin update are enumerated in D20.
- Statuses survive restart.
- The export is made while a status filter and a collapsed group are active. It still holds every manifest row, with service, category, status, and whether a shipped guide existed. Where the user wrote their own guide, it holds their sections or their pasted note and says they are theirs. It does not hold the address list. A service the user added by name is included and says they added it. D19 is the enumerated file. It holds no body canary and no secret canary.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `export-canary` | A checklist built over bodies and a stored secret, all carrying canaries | GM-26, GM-27 | stored in `gmail-checklist-ready-to-export`, then export Markdown and CSV |
| `downlink-cancel` | Open the hand-over and cancel. Downlink gains nothing, and the checklist is unchanged | GM-33 | stored in `gmail-downlink-ready` |
| `downlink-none-ticked` | Untick every row. Downlink gains nothing. Whether Confirm is offered is not asserted | GM-33 | stored in `gmail-downlink-ready` |
| `downlink-turned-off` | Turn Downlink off in app settings and return to the checklist. Send to Downlink is gone. Turn it on again and it is back | GM-33 | stored in `gmail-downlink-ready` |
| `downlink-large` | The `large` checklist of 600 services. Every row is listed and reachable in the hand-over, and Downlink gains every ticked row | GM-33 | stored in `gmail-checklist-mixed`, the `large` Downlink variant |
| `downlink-empty-checklist` | No services. Downlink gains nothing. What the hand-over shows is not asserted | GM-33 | stored in `gmail-scan-empty`, the Downlink variant |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-checklist-mixed` | D10 `small` statuses, with two user category moves and a custom order. The script also adds `Lumen Ferry` and marks it skipped. The manifest records the order for each filter it uses. One variant has Shopping collapsed. One variant has the `large` checklist, with Downlink installed and on. |
| `gmail-checklist-ready-to-export` | Tomás, AI never turned on, app password stored. The app runs on its shipped catalog. In unit tests, D20's dataset-local catalog v1 is loaded beside it. The script runs in order: 1. add the three D19 names; 2. move each row whose D19 category differs from its scan category, in table order (the manifest lists the scan category of each row); 3. mark the D19 statuses in table order; 4. write the D19 own guides and the added task, exactly as D19 gives them, on those four rows and no other; 5. move `key-locker.test` above `clock-shop.test`; 6. in unit tests, swap the dataset-local catalog from v1 to v2 as a plugin update, leaving the shipped catalog as it was; 7. filter to to do; 8. collapse Shopping; 9. export Markdown, then CSV. |
| `gmail-downlink-ready` | Tomás. `gmail-checklist-ready-to-export` through step 8, with the filter on to do and Shopping collapsed. Nothing is exported. Downlink is installed and on, and holds no services. AI never turned on. One variant has Downlink installed and off, and one has it not installed. |
| `gmail-downlink-sent` | From `gmail-downlink-ready`, the D21 first send is done. Downlink holds the 21 services. |

## Gaps

- **Export format.** Resolved 2026-10-29. Markdown or CSV, chosen in the save dialog. The layout is not set, so D19 checks content only.
- **What the export may still contain.** It must omit the address list, bodies, and the app password. It does not say whether domains, counts, kinds, or the shipped guide's paragraphs or sources may appear.
- **Collapsed count under a filter.** Resolved 2026-10-29. A collapsed group counts the rows the filter shows: Shopping under to do shows 4.
- **Next and collapsed groups.** Resolved 2026-10-29. Next opens the next row in a collapsed group and opens that group.
- **Filter on an empty category.** Resolved 2026-10-29. The category filter offers only categories with services, so Social is not offered once it is empty. The none-match check uses the status filter "done" on `gmail-service-just-added`.
- **A real domain's shipped guide.** It comes from the shipped catalog, which the test data cannot know. Resolved 2026-11-06 (E2E-049): D19's and D20's shipped-guide lines are checked in unit tests on the dataset-local catalog, and the E2E walk asserts nothing about a shipped guide.
- **The update note in the export.** Resolved 2026-10-29. The export does not say whether our guide was updated.
- **Send to Downlink, the receiving side.** APP-37 and DR-05 are outside this spec's reading. D21 checks what Downlink holds after a send. It does not check how Downlink matches a service already there, how it shows an added service with no domains, or what it does with one it already holds that the user typed.
- **Send to Downlink, which domains.** GM-33 says each service shows its domains. It does not say whether those are the seen subdomains, the organization domain, or both. D21 accepts any of the allowed set.
- **Uncovered tab in the export.** GM-27 says whether a shipped guide existed for each task. Layout is not asserted, so a check cannot show which task a marker sits under. Only that the task names are present.
