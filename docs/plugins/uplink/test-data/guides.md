# Uplink test data: Service guides

Flows: Guided account updates (the service guides and their tasks). Shared rules and personas are in [core.md](core.md).

## Rules

- A shipped guide in a dataset-local catalog has at least three sections. At least one holds a paragraph and at least one holds steps. At least one has no link buttons, and at least one has two or more (GM-16, APP-24; 2026-10-29).
- Shipped guide text holds the marker `DLPH-OUR-GUIDE-<version>-<n>`, so a check can tell which guide version is on screen (GM-16, GM-31; 2026-10-29).
- A link button's label holds `DLPH-LINK-<n>`. Its address is `https://help.<service>.test/<path>` or a real service's public help page. Labels include non-ASCII text, a very long label, and a label with Markdown and CSV special characters (GM-16, GM-31; 2026-10-29).
- Plugin-update tests use two seeded shipped-guide snapshots, v1 and v2, for the same invented `.test` services. Each snapshot names its seed and its date and does not depend on the clock (GM-16, GM-31, APP-05; 2026-10-29).
- From v1 to v2, the update state includes a service whose guide changes and that has an own guide, a service whose guide changes and that has none, and a service whose guide is unchanged and that has an own guide. The manifest marks where the update note is expected (GM-16, GM-31; 2026-10-29).
- The update-note script runs, in order: View, Back to yours, leave the service and return, pause and restart, then Use our guide or edit mine. The manifest records whether the note is present after each action. Status is unchanged throughout (GM-31; 2026-10-29).
- The section-collapse script collapses a section, leaves the service, and returns. The manifest expects every section open again (GM-16; 2026-10-29).
- Fixtures may include a section with an empty heading, a section with empty text, a link with a non-https address, and a service that gains a shipped guide only in v2. Data asserts nothing about these until a story decides them (GM-16, GM-31; 2026-10-29).
- A guide that is unchanged from v1 to v2 keeps its `-v1-` markers in v2, so the marker's version names the text and not the snapshot. (2026-10-29)
- An enumerated dataset does not assert the shipped-guide column for a real domain, because only the dataset-local catalog is known. (2026-10-29)
- Shipped link labels use `DLPH-LINK-1` to `19`, and own-guide labels start at `21`, so a check can tell them apart. Own-guide markers in D20 start at `11`, apart from D19's. (2026-10-29)
- A passing run shows that no fake SMTP or IMAP server, link stub, or assistant stub receives a `DLPH-OWN-GUIDE-` marker (GM-31; 2026-10-29).
- A shipped guide in a dataset-local catalog has at least one source and one checked date. The date comes from the snapshot, not the clock, and differs by guide and version, so a check can tell them apart. A guide unchanged from v1 to v2 keeps its date. (2026-11-02)
- A check of the shipped catalog finds a source with an address and a date on every guide with steps. It asserts no fact values. (2026-11-02)
- Own-guide markers `16` and `17` are used by the D20 fixtures. (2026-11-02)
- A dataset-local shipped guide has four tabs. The three-section rule applies to its Change email tab, and every other covered tab has at least one section (GM-16; 2026-11-07).
- Every v1 guide has at least one uncovered tab. At least one guide has a help link, and at least one has none (GM-16; 2026-11-07).
- Each covered tab has its own sources and checked date. Dates differ by tab, guide, and version, and a tab unchanged from v1 to v2 keeps its date (GM-16; 2026-11-07).
- Shipped markers number across the catalog and its tabs, and the manifest records each marker's tab. `-1` to `-9` are Change email, and new tabs start at `10`. Shipped labels go on to `DLPH-LINK-10`, and shipped sources go on to `12` (GM-16, corrected 2026-11-07). (GM-16; 2026-11-07)
- The manifest records each row's expected suggestion, whether it comes from the guide or the category, and the tab that opens first (GM-34; 2026-11-07).
- The dataset-local catalog holds one guide whose named suggestion differs from its category default, and one guide that names none (GM-34; 2026-11-07).
- A suggestion of Other emails or Delete account appears only in a separate catalog variant (GM-34; 2026-11-07).
- A real-domain row's suggestion is not asserted, since it may come from the shipped catalog (GM-34, GM-27; 2026-11-07).
- The update note is expected per tab, and the manifest records it per tab (GM-31; 2026-11-07).
- A shape check of the shipped catalog finds that every named suggestion is Change email or Unsubscribe, and that every tab with steps has a source and a date. It asserts no fact values (GM-16, GM-34; 2026-11-07).
- No dataset-local guide covers Delete account (GM-16; 2026-11-07).
- A covered Other emails tab is one section of one line with one link button, and only on a Finance, Government, Health, Work, Social, or Subscriptions guide (GM-16; 2026-11-07).
- The three-section rule applies to a Change email tab outside Newsletters. A Newsletters guide has no Change email steps (GM-16; 2026-11-07).
- The shipped catalog shape check also finds no covered Delete account tab, no Newsletters guide with Change email steps, and every covered Other emails tab as one section with one link on a guide in those six categories. It asserts no fact values (GM-16; 2026-11-07).
- The unsubscribe link comes from the newest mail that has one, by its Date header. A message with no Date is never the newest. An https value comes before a mailto value, and no other scheme is offered (GM-16; 2026-11-07).
- The Unsubscribe tab's archive link is checked against the List-Unsubscribe values in the D17 manifest. No `javascript:` or `http:` value reaches the link stub (GM-16; 2026-11-07).
- "Our guide was updated" is staged as a second shipped version of the same service's guide, made from the seed, with a later checked date and a new source number from 1 to 19 (GM-16, GM-31; 2026-11-09).
- A task the user added has a plain invented name, and its sections take their own `DLPH-OWN-GUIDE-<n>` number, apart from the Change email tab's (GM-31; 2026-11-09).

The rules from the 2026-11-13 refresh:

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-16 | Data markers | A found guide on a D20 service is checked in D22, in guides-tab/, and D20 holds none | GM-16, GM-38 | 2026-11-13 |
| R-05 | Never sent or stored | The rule that no stub receives a `DLPH-OWN-GUIDE-` marker covers the Claude stub too | GM-16, GM-31 | 2026-11-13 |

## Datasets

### D20. Service guides, own guides, and a plugin update

Covers: APP-24 (sections as GM-16 and GM-31 use them), GM-16, GM-31, GM-34. Seed `20261028`. Mara on the D17 mailbox, AI never turned on. It starts from `gmail-scan-complete`. No new mailbox.

Starts from: `gmail-scan-complete`, `gmail-guides-before-update`, `gmail-guides-after-update`.

**Where it is checked.** D20 is checked in unit tests, which load its dataset-local catalog beside the shipped catalog. The update swaps v1 for v2 and leaves the shipped catalog as it was. The app's E2E walk runs on the shipped catalog only, so it does not walk D20, and it asserts nothing about a real domain's guide (E2E-049). A found guide (GM-38) on a D20 service is checked in D22, in [guides-tab/](guides-tab/README.md). D20 holds none.

**Catalog v1** is dataset-local, seed `20261028`, dated 2026-10-01. **Catalog v2** has the same seed and is dated 2026-10-20. Neither depends on the clock. Each guide has four tabs: Change email, Other emails, Unsubscribe, and Delete account. The sections listed below for each service are its Change email tab. Every section's text holds `DLPH-OUR-GUIDE-<version>-<n>`. Markers number across the catalog and its tabs, and the manifest records the tab of each marker. Each covered tab lists its own sources and one checked date. Every v1 guide has at least one tab its sources do not cover. Each address holds `DLPH-SOURCE-<n>`. No guide covers Delete account. Markers `-v1-11`, `-v1-12`, and `-v1-14`, and sources `8` and `10`, are retired and not reused.

- `first-harbor-bank.test`:
  - S1 is a paragraph (`-v1-1`) with two buttons. "Contact info DLPH-LINK-1" goes to `https://help.first-harbor-bank.test/profile/contact`. "Sécurité et accès DLPH-LINK-2" goes to `https://help.first-harbor-bank.test/security`.
  - S2 is three steps (`-v1-2`) with no buttons.
  - S3 is two steps (`-v1-3`) with one button. Its label is a 300-character sentence ending in `DLPH-LINK-3`.
  - The catalog entry also names one domain and one `dlph-addr-90@first-harbor-bank.test` address that D17 never uses.
  - Its sources are `https://help.first-harbor-bank.test/DLPH-SOURCE-1/contact` and `https://help.first-harbor-bank.test/DLPH-SOURCE-2/security`, checked 2026-09-21.
  - The guide names Change email as suggested.
  - Other emails is one section, the one line `-v1-10`, with the button "Codes et alertes DLPH-LINK-9". Its source is `https://help.first-harbor-bank.test/DLPH-SOURCE-7/alerts`, checked 2026-09-24.
  - Unsubscribe is not covered. The guide's help link is `https://help.first-harbor-bank.test/`.
  - Delete account is not covered, and shows the help link.
- `city-permits.gov.test`:
  - S1 is a paragraph (`-v1-4`) with no buttons.
  - S2 is four steps (`-v1-5`) with the button ``Portal | *Sign in*, "now" `here` DLPH-LINK-4``.
  - S3 is a paragraph (`-v1-6`) with two buttons, "Помощь DLPH-LINK-5" and "連絡先の変更 DLPH-LINK-6", on `https://help.city-permits.gov.test/…`.
  - Its source is `https://help.city-permits.gov.test/DLPH-SOURCE-3/change-email`, checked 2026-09-22.
  - The guide names no suggestion.
  - Other emails, Unsubscribe, and Delete account are not covered, and the guide has no help link.
- `greenleaf-clinic.test`:
  - S1 is a paragraph (`-v1-7`) with "مساعدة DLPH-LINK-7" and "Patient portal DLPH-LINK-8".
  - S2 is three steps (`-v1-8`) with no buttons.
  - S3 is a paragraph (`-v1-9`) with no buttons.
  - Its source is `https://help.greenleaf-clinic.test/DLPH-SOURCE-4/portal`, checked 2026-09-23.
  - The guide names Unsubscribe as suggested, which is not the Health default.
  - Unsubscribe is steps `-v1-13` with "Newsletter DLPH-LINK-10", and source `https://help.greenleaf-clinic.test/DLPH-SOURCE-9/newsletter`, checked 2026-09-26.
  - Other emails is not covered. The help link is `https://help.greenleaf-clinic.test/`.
  - Delete account is not covered, and shows the help link.
- `harbor-weekly.test` has no guide in v1 or v2, so no tab is covered.

Catalog v2 changes:

- First Harbor Bank's S2 gains a fourth step, and all three of its sections carry `-v2-` markers. It adds `https://help.first-harbor-bank.test/DLPH-SOURCE-5/email`, and its date becomes 2026-10-14.
- City Permits' S3 text changes, and its markers become `-v2-`. Its date becomes 2026-10-15.
- Greenleaf is byte-for-byte unchanged and keeps its `-v1-` markers.
- First Harbor Bank's Other emails tab changes to `-v2-10`, still one line with its button. It adds `https://help.first-harbor-bank.test/DLPH-SOURCE-11/alerts`, and its date becomes 2026-10-16. Every other new tab is unchanged and keeps its `-v1-` markers and date. Named suggestions are the same as in v1.

**Script before the update** (`gmail-guides-before-update`), in order. Every own guide is on the Change email tab unless the step names another tab.

1. Filter to Finance and open First Harbor Bank.
2. Collapse S2, switch to Other emails, then back to Change email. Then open City Permits and return to First Harbor Bank.
3. Press DLPH-LINK-1 and return.
4. On First Harbor Bank, save own sections. S1 is a paragraph `DLPH-OWN-GUIDE-11-S1` with the button "Mein Profil DLPH-LINK-31", which goes to `https://help.first-harbor-bank.test/profile/contact,email|new(1)#step%202`. S2 is three steps holding `DLPH-OWN-GUIDE-11-S2`.
5. On Greenleaf, pick the Change email tab, then save sections `DLPH-OWN-GUIDE-12-S1`. Then paste the note `DLPH-OWN-GUIDE-12-NOTE`. Then go back to sections and save `DLPH-OWN-GUIDE-12-S1` again.
6. On Harbor Weekly, on the tab that opens first, mark done. Then paste the note `DLPH-OWN-GUIDE-13-NOTE`, then press Clear.
7. On City Permits, save the section `DLPH-OWN-GUIDE-14-S1`, then press "Use our guide".
8. On First Harbor Bank's Unsubscribe tab, save the own section `DLPH-OWN-GUIDE-18-S1`. On Greenleaf's Unsubscribe tab, save `DLPH-OWN-GUIDE-20-S1`, then press "Use our guide".
9. On First Harbor Bank, add a task named `Close joint account`. Give it the section `DLPH-OWN-GUIDE-19-S1` and the button "Konto DLPH-LINK-32", which goes to `https://help.first-harbor-bank.test/joint`. Then try to add the empty name, `unsubscribe`, and `CLOSE JOINT ACCOUNT`. Then rename the task to `Cerrar cuenta | "conjunta"`.
10. Mark First Harbor Bank done, Greenleaf unsubscribe, and City Permits skipped.
11. Pause and restart.

**Script after the update** (`gmail-guides-after-update`):

1. Update from v1 to v2.
2. Run the update-note script on First Harbor Bank: View, Back to yours, leave and return, pause and restart.
3. Then run one of two branches. Branch A: press "Use our guide". Branch B: edit S2 of mine and Save, then restart.

**A passing run shows**:

- **Shipped sections.** The Change email tab shows the three shipped sections in order. Each has its heading and text, steps are numbered, and every `DLPH-LINK-` label sits on its section. S2 of First Harbor Bank has no button. Each guide lists its manifest sources and its checked date. The date's format is not asserted.
- **Collapse.** After the tab switch in step 2, S2 is still collapsed and S1 and S3 are open. After leaving for City Permits and returning, all three sections are open again.
- **Tabs.** Every service shows the four tabs in this order. First Harbor Bank and City Permits open on Change email, and Greenleaf and Harbor Weekly open on Unsubscribe. The tab that opens first is marked suggested, and no other tab is. Harbor Weekly says on every tab that we have no guide. Our four tabs have no rename or remove control.
- **Uncovered tabs.** First Harbor Bank's Unsubscribe tab and Greenleaf's Other emails tab say our sources do not cover the task, and each shows its help link. Pressing First Harbor Bank's help link records exactly `https://help.first-harbor-bank.test/` at the link stub. City Permits' uncovered tabs say the same, with no help link. The wording is not asserted. Every service's Delete account tab says our sources do not cover it. First Harbor Bank and Greenleaf show their help link there, and City Permits shows none. Harbor Weekly says we have no guide.
- **Other emails.** First Harbor Bank's Other emails tab is one section of one line and one button, `DLPH-LINK-9`.
- **Sources per tab.** Each covered tab lists only its own manifest sources and date. For example, First Harbor Bank's Other emails tab shows `DLPH-SOURCE-7` and 2026-09-24, and neither `-1` nor `-2`.
- **Tabs are separate.** After step 8, First Harbor Bank's Unsubscribe tab shows only `18-S1` and says the guide is the user's. Its Change email tab still shows `11-S1` and `11-S2`. Greenleaf's Unsubscribe tab shows `-v1-13` with no `20` marker, and its Change email tab still shows `12-S1`.
- **Added task.** After step 9, one tab follows our four. It is named `Cerrar cuenta | "conjunta"` and shows `19-S1` and `DLPH-LINK-32`. The three refused names added nothing. It is never marked suggested.
- **Suggestion.** Each row's tag names the manifest suggestion: First Harbor Bank and City Permits Change email, and Greenleaf and Harbor Weekly Unsubscribe. No status changes on opening a service or a tab. The tag's wording is not asserted.
- **Opening a link.** Pressing DLPH-LINK-1 records exactly `https://help.first-harbor-bank.test/profile/contact` in the link stub. Coming back, the Finance filter is still applied and First Harbor Bank is still open. No browser opens and no network is used.
- **Facts line.** The open service shows the D17 manifest message count, the earliest and latest dates, and the kinds in rule order, with the seen domains and `dlph-addr-` addresses. It shows no subject, no body canary, and neither unseen catalog value. The list rows hold no `dlph-addr-` address.
- **Own guides.** After step 4, First Harbor Bank shows only `11-S1` and `11-S2`, says the guide is the user's, and shows no `DLPH-OUR-GUIDE-` marker and no `DLPH-SOURCE-` address, and has no sources label. After step 5, only `12-S1` shows, never together with `12-NOTE`. After step 6, Harbor Weekly shows the gap again with no `13` marker, and its status is still done. After step 7, City Permits shows `-v1-4` to `-v1-6` and `DLPH-SOURCE-3`, and no `14` marker. `11`, `12`, `18`, `19`, `DLPH-LINK-32`, and the task name `Cerrar cuenta | "conjunta"` survive the restart.
- **After the update.** Statuses are unchanged. First Harbor Bank shows `11-S1` and `11-S2`, and the note is present. City Permits shows `-v2-` markers and the date 2026-10-15, with no note. Greenleaf shows `12-S1` and no source, with no note. Harbor Weekly shows the gap. No real-domain row shows the update note, because none has an own guide. The note shows on First Harbor Bank's Change email tab only. Its Other emails tab shows `-v2-10`, `DLPH-SOURCE-11`, and 2026-10-16, with no note. `18-S1` stays on Unsubscribe, with no note. The added task keeps its name, `19-S1`, and `DLPH-LINK-32`, with no note. In Branch A, "Use our guide" on Change email leaves `18` and `19` in place.
- **Update note script.** The note is present after each action in the script, and status stays done throughout. View shows only `-v2-` First Harbor Bank markers, with `DLPH-SOURCE-1`, `-2`, and `-5` and the date 2026-10-14, and cannot be edited. Back to yours shows `11` again with no source. In Branch A, `-v2-` shows with those sources, `11` is gone, and the note is gone. In Branch B, the edited `11-S2` shows, and the note stays gone after the restart.
- **Shipped catalog.** A shape check of the shipped catalog finds at least one source, with an address and a date, on every guide with steps. It also finds that no guide covers Delete account, that no Newsletters guide has Change email steps, and that every covered Other emails tab is one section with one line and one link, on a Finance, Government, Health, Work, Social, or Subscriptions guide. It asserts no fact values.
- **Not sent.** No fake SMTP or IMAP server, link stub, assistant stub, or Claude stub receives any `DLPH-OWN-GUIDE-` marker, `18`, `19`, and `20` included. No fake SMTP or IMAP server, and no assistant stub or Claude stub, receives a List-Unsubscribe value. Only the link stub does, and only for the link pressed.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `checklist-empty` | A scan found no services | GM-16, GM-18, GM-27 | stored in `gmail-scan-empty` |
| `guide-v2-plus-new` | Catalog v2, plus a shipped guide for `harbor-weekly.test`. Asserts nothing yet. Its guide lists one source, `DLPH-SOURCE-6`. As a Newsletters guide, it has no Change email steps and no Other emails tab. | GM-16, GM-31 | unit |
| `guide-empty-heading` | A section with an empty heading. Asserts nothing yet. | APP-24, GM-16 | unit |
| `guide-empty-text` | A section with empty text. Asserts nothing yet. | APP-24, GM-16 | unit |
| `guide-link-not-https` | Buttons on `http://`, `mailto:`, and `javascript:` addresses. Asserts nothing yet. | GM-16, GM-31 | unit |
| `own-sources-all-blank` | From `gmail-guide-saved-with-sources`, blank every section and Save. It works like Clear: the shipped guide returns, and no 101-up source remains | GM-31 | typed at `gmail-guide-saved-with-sources`, blank every section on row A and Save |
| `own-sources-update` | A proposal with sources is saved on a row whose guide changes in v2. The manifest names the row. After the update, the proposal markers and its sources stay and the note shows. View shows the v2 sources, and Back to yours shows the proposal's | GM-31 | stored in `gmail-guide-saved-with-sources`, then update the plugin to catalog v2 |
| `guide-paragraphs-only` | A separate catalog variant with a shipped guide of paragraphs and no sources. The guide shows. How it reads is not asserted | APP-24, GM-16 | unit |
| `own-link-address` | Own-section buttons. `help.first-harbor-bank.test/email` saves as `https://help.first-harbor-bank.test/email`. `HTTPS://help.first-harbor-bank.test/email` gets no second prefix. `mailto:help@example.test`, `ftp://help.first-harbor-bank.test/a`, and `javascript:void(0)` each say "Use a web address" under the field, and Save waits. After the fix, Save works | GM-31 | typed at `gmail-guides-before-update`, on a First Harbor Bank button address |
| `own-save-blanks` | Sections: S1 is `DLPH-OWN-GUIDE-16-S1` with one filled button and one blank button. S2 has an empty heading and empty text. Save keeps S1 and the filled button only | GM-31 | typed at `gmail-guides-before-update`, in First Harbor Bank's sections |
| `own-save-nothing-left` | Every section and button is blank. On a service with a shipped guide the shipped sections show. With none, the gap shows | GM-31 | typed at `gmail-guides-before-update`, on First Harbor Bank, then on Harbor Weekly |
| `own-cancel` | Edit First Harbor Bank's `11-S2` to hold `DLPH-OWN-GUIDE-17-S1`, then Cancel. `11-S2` is unchanged and `17` is nowhere. On a service with no guide, Cancel leaves the gap. With `18-S1` on First Harbor Bank's Unsubscribe tab, editing it and then pressing Cancel on Change email leaves `18-S1` unchanged | GM-31 | typed at `gmail-guides-before-update`, on First Harbor Bank, then on Harbor Weekly |
| `update-note-cancel` | From `gmail-guides-after-update`, edit S2 and Cancel. `11-S2` is unchanged, and the note is still there | GM-31 | typed at `gmail-guides-after-update`, on First Harbor Bank |
| `own-note-long` | A pasted note of 100,000 characters with mixed CRLF and LF, a tab, and CJK, ending in `DLPH-OWN-GUIDE-15-NOTE`. The marker survives a restart, an update, and the CSV round trip. Line endings are not asserted. | GM-31, GM-27 | typed at `gmail-guides-before-update`, paste it on Harbor Weekly, then restart and update |
| `suggest-by-category` | Move `harbor-weekly.test` from Newsletters to Unsorted, then Shopping, then Finance. Its tag goes Unsubscribe, then none, then Unsubscribe, then Change email. Each time, the service opens on that tab marked suggested. Under Unsorted, it opens on Change email and no tab is marked. Status stays to do | GM-34, GM-16 | typed at `gmail-scan-complete`, moving the Harbor Weekly row |
| `suggest-named-stays` | Move Greenleaf to Unsorted, then Shopping, then back to Health. It stays Unsubscribe and opens there. Move City Permits to Newsletters, where it becomes Unsubscribe, then back, where it becomes Change email again. Statuses unchanged | GM-34 | typed at `gmail-guides-before-update` |
| `guide-suggests-other-task` | A separate catalog variant of v1 in which First Harbor Bank (Finance) names Delete account and Greenleaf (Health) names Other emails as suggested. Neither of those tabs is marked suggested, and no tag names it. Both rows fall back to their category: Change email, which opens first and is marked. When Greenleaf is moved to Shopping, it becomes Unsubscribe. Moved back to Health, it is Change email again. Statuses are unchanged | GM-34, GM-16 | unit |
| `guide-v2-new-suggestion` | A separate catalog variant of v2, dated 2026-10-20, in which City Permits' guide names Unsubscribe, and its Unsubscribe tab is covered by steps `-v2-15` with source `https://help.city-permits.gov.test/DLPH-SOURCE-12/newsletter`, checked 2026-10-17. After the update, City Permits opens on Unsubscribe, marked suggested, and its status stays skipped with no tag. When marked to do, its tag names Unsubscribe. When moved to Newsletters and back to Government, it stays Unsubscribe. The added task on First Harbor Bank is still never suggested | GM-34, GM-16 | unit, from `gmail-guides-before-update`, then update to this variant |
| `own-task-names` | On First Harbor Bank, add tasks named `連絡先`, a 300-character name, `<SP>Kontakt<NBSP>`, `<TAB>close joint account<SP>`, `<SP>Other Emails`, a name of only spaces, then only a tab and two no-break spaces, then only an ideographic space (U+3000). `連絡先`, the long name, and `Kontakt` each add one tab, and the last is named `Kontakt` with nothing at either end. Every other try adds nothing, and the tab count is unchanged after each one. A rename follows the same rules | GM-31 | typed at `gmail-guides-before-update`, on First Harbor Bank |
| `own-task-remove` | Remove on the added task asks first. Keep leaves it. Remove deletes the tab, and `19` and `DLPH-LINK-32` are nowhere. Other tabs, `11`, `18`, and status unchanged | GM-31 | typed at `gmail-guides-after-update`, on First Harbor Bank |
| `own-tab-clear` | On First Harbor Bank's Unsubscribe tab, Clear. The not-covered message and help link return. `11` and the added task are unchanged | GM-31 | typed at `gmail-guides-before-update`, on First Harbor Bank's Unsubscribe tab |
| `unsub-https-with-post` | Harbor Weekly's one message has an https List-Unsubscribe and List-Unsubscribe-Post. Its Unsubscribe tab says we have no guide, and it offers that https value from the D17 manifest, with the mail's date. Pressing it records exactly that value at the link stub. Nothing is posted to it, and no network is used. | GM-16 | stored in `gmail-scan-complete`, open Harbor Weekly's Unsubscribe tab and press the link |
| `unsub-mailto-and-https` | Greenleaf's one List-Unsubscribe header holds a mailto value and an https value. The tab offers the https value only. Pressing it records exactly that value at the link stub, and the fake SMTP server receives nothing. | GM-16 | stored in `gmail-scan-complete`, open Greenleaf's Unsubscribe tab and press the link |
| `unsub-mailto-only` | In the `scan-list-unsubscribe-only` variant, List Only's header has only a mailto value. The tab offers it. Pressing it records exactly that value at the link stub, and no mail is sent. | GM-16 | typed at `gmail-prepare-started`, pick the `scan-list-unsubscribe-only` variant, run the scan, then open List Only's Unsubscribe tab |
| `unsub-none-in-mail` | First Harbor Bank's mail has no list headers, and City Permits has only mail Mara sent. Neither Unsubscribe tab offers a link from the archive. | GM-16 | stored in `gmail-scan-complete`, open each one's Unsubscribe tab |
| `unsub-added-service` | Lumen Ferry has no mail, so its Unsubscribe tab offers no link. | GM-16, GM-32 | stored in `gmail-service-just-added`, open Lumen Ferry's Unsubscribe tab |
| `unsub-newest-lacks-link` | A D17 variant in which Bright Loom's 2022-01-01 message carries an https List-Unsubscribe on `bright-loom.test` and its newest, 2022-12-31, has none. The tab offers the 2022-01-01 link and says that date. | GM-16 | typed at `gmail-prepare-started`, pick the D17 variant, run the scan, then open Bright Loom's Unsubscribe tab |
| `unsub-newest-by-date` | A D17 variant in which each of Clock Shop's five messages carries its own https List-Unsubscribe, the mbox holds them in reverse date order, and a sixth message with no Date header and its own link comes last. The 2030-01-01 message's link is offered, and the 1970 and no-Date links never are. | GM-16 | typed at `gmail-prepare-started`, pick the D17 variant, run the scan, then open Clock Shop's Unsubscribe tab |
| `unsub-bad-scheme` | A D17 variant in which Blue Kettle's message has `List-Unsubscribe: <javascript:void(0)>` and, in a second variant, only an `http://` value on `blue-kettle.test`. Neither is offered, and nothing reaches the link stub. | GM-16 | typed at `gmail-prepare-started`, pick the D17 variant, run the scan, then open Blue Kettle's Unsubscribe tab |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-guides-before-update` | Mara. D20's dataset-local catalog v1 is loaded beside the shipped catalog, and the D20 before-update script is done. Unit tests only (E2E-049). |
| `gmail-guides-after-update` | `gmail-guides-before-update`, then the update to catalog v2. First Harbor Bank's note is pending. |
| `gmail-guide-own-updated` | `gmail-scan-complete` (D17), with the open service a D17 catalog hit outside Newsletters, such as Finance. Its Change email tab holds the user's own guide in 3 sections, `DLPH-OWN-GUIDE-1-S1` to `-S3`: a paragraph, steps, and one with a link button to a `.test` page. The shipped guide for it was since replaced by a newer version, with a later checked date and a new `DLPH-SOURCE-<n>`, so the tab shows mine with the updated note, View, and Use our guide. An added task tab after our four, "Move saved addresses", holds `DLPH-OWN-GUIDE-2-S1` and `-S2`, not suggested. The other tabs show the shipped guide unchanged (GM-16, GM-31; 2026-11-09). |
| `gmail-guide-own-note` | `gmail-scan-complete` (D17), with the open service a D17 catalog miss. Its Change email tab holds one pasted note, `DLPH-OWN-GUIDE-3-NOTE`, of 4 lines with a `.test` address, a `|`, and a `#`, and no sections. The other tabs say we have no guide yet. Status to do. A passing run never shows sections and the note together for this service (GM-16, GM-31; 2026-11-09). |

## Gaps

- **A new guide on a moved service.** The stories do not say whether a newer catalog's new guide attaches to a service the user already moved.
- **What a collapsed section shows.** APP-24 is outside what the designer may read. A count of steps or links on a collapsed section is not asserted.
- **Cancel in the editor.** Resolved 2026-10-29. Cancel changes nothing and does not clear the note. Only Save or "Use our guide" does.
- **Saving no sections.** Resolved 2026-10-29. Save drops blank sections and blank buttons. If nothing is left, Save works like Clear.
- **A button that is not https.** Resolved 2026-10-29 for the user's own guide. An address without a scheme gets `https://`. Any other scheme says "Use a web address" and Save waits. A shipped guide is checked when it is built, so `guide-link-not-https` still asserts nothing for shipped files.
- **Own guide length.** Resolved 2026-10-29. There is no limit. `own-note-long` checks a long note.
- **Source shape.** APP-24 is outside what the designer may read. Each guide has one date, so one date per guide or per page both pass. The marker sits in the address, so a title may or may not show. Only the address and date are asserted.
- **A note over sources.** GM-31 says saved sources stay with the guide. GM-27 says "my pasted note and its sources". Neither says for certain what happens to sources when a note replaces the sections, or when sections replace the note. Data asserts nothing about it.
- **A button on `http://`.** The resolved gap says any other scheme is refused. GM-31 asks for a web address, and `http://` is one. `own-link-address` does not use it until this is settled.
- **A blank made of spaces.** GM-31 does not say whether a section of only spaces is blank. `own-save-blanks` uses empty fields only.
- **A paragraphs-only guide.** GM-16 lets it have no source. The stories do not say what the service shows then.
- **D20's persona.** Resolved 2026-11-06. D20 is Mara, as `gmail-scan-complete` is.
- **Help strip wording.** GM-34 says the help calls the suggestion only a suggestion. Data checks that the strip is there, not its words.
- **Coverage by category.** GM-16 lists which tasks fit a category. It does not say whether a Finance, Government, or Health guide must cover Other emails or may leave it uncovered (City Permits and Greenleaf do). It does not say whether a guide may cover Unsubscribe, or for which categories (Greenleaf, `guide-v2-new-suggestion`). It does not say whether coverage follows the shipped category or the user's move.
- **The assistant area.** Addressed in the 2026-11-13 refresh: D16 in assistant.md gains a line that no assistant stub or Claude stub receives a List-Unsubscribe value.
