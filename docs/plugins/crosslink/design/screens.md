# Crosslink screens

Frames in [docs/design/frames/crosslink](../../../design/frames/crosslink), drawn to the [design system](../../../design/design-system.md). Each one is 1280 by 800, with the app shell on the left, Uplink, Downlink, and Crosslink installed, and Crosslink highlighted. AI is off unless the frame is under With the assistant. See [design frames](../../../design/frames.md). The rendered PNGs are in [docs/design/review/crosslink](../../../design/review/crosslink), and the [storyboard](../../../design/review/crosslink/storyboard.md) shows them in the order of this list.

No Crosslink code exists yet, so each Reach is `none` until Step 4 builds the screen and its scenario.

The plugin opens on an overview of four blocks (Prepare, Move, Clean up, Strengthen), with any export still on disk in a strip above them (D-PW-010).

- **Prepare** is a part page with four steps: where your sign-ins are, the manager, setting it up, and where codes go (D-PW-009).
- **Each source** has one part page: its Move steps, then its Clean up steps, with a Select above them to switch source (D-PW-007). An authenticator's page holds its code steps.
- **Strengthen** is shaped like Uplink's checklist (D-PW-011).
- **Page styles.** Until Crosslink has its own, the frames borrow Uplink's and Downlink's page classes where the shape is the same (`gm-MoveSteps-`, `gm-Prepare-`, `gm-Checklist-`, `dr-Overview-`). Step 4 writes `pw-` page styles (D-PW-013), and `pnpm design:capture` redraws the frames from the app.

## Overview

| Frame | Stories | Reach | Shows |
| --- | --- | --- | --- |
| `pw-overview-start` | PW-01, PW-02 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Nothing ticked yet.<br>• About this plugin: what it does; it never holds a password or signs in<br>• What it keeps stays on this computer<br>• Prepare is Suggested next, with Say where your sign-ins are<br>• Move, Clean up, and Strengthen say what fills them |
| `pw-overview` | PW-01 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Mid-move, for Rhea Marlow's five sources.<br>• Exports to delete: Chrome Passwords.csv still in ~/Private, with Delete it (D-PW-010)<br>• Move is Suggested next, each source with the step it waits on<br>• Clean up lists Chrome, personal; Strengthen counts 214 to do, 11 important or starred |

## Prepare

| Frame | Stories | Reach | Shows |
| --- | --- | --- | --- |
| `pw-prepare-sources` | PW-02 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Where your sign-ins are.<br>• Help: Crosslink does not look in browsers, and why<br>• Tick boxes for browsers, phones, and authenticator apps<br>• Your sources, each named: Chrome twice, for two profiles<br>• The phone says how its sign-ins move<br>• Add another Chrome profile |
| `pw-prepare-sources-remove` | PW-02 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Remove a source whose export is still on disk.<br>• What is deleted, and which sites stay in Strengthen<br>• A "!" line names the file and its folder<br>• Keep it, Delete the file first, or Remove |
| `pw-prepare-manager` | PW-03 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Choose a manager, nothing picked (D-PW-008).<br>• Help: a fixed order, not a ranking; not paid by any of them<br>• Bitwarden, KeePassXC, and Proton Pass as option cards with the same facts<br>• One I already use<br>• The checked date and sources; the use button waits for a pick |
| `pw-prepare-manager-own` | PW-03 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | One I already use picked, 1Password typed.<br>• Its guides are general, and it says so<br>• Use 1Password |
| `pw-prepare-setup` | PW-04 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Set up Bitwarden, waiting on you.<br>• Help: Crosslink cannot check it, and does not keep the main password<br>• A guide: create the account, keep its recovery details<br>• Then add the extension to each browser kept<br>• Mark set up |
| `pw-prepare-codes` | PW-11 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Where codes go, the fourth Prepare step (D-PW-009).<br>• Help: the trade-off, apart or together, in plain words<br>• Ente Auth, 2FAS, Aegis, and Proton Authenticator as option cards<br>• Then Bitwarden's own codes, on Premium<br>• Shown because Authy is a source |

## Move

| Frame | Stories | Reach | Shows |
| --- | --- | --- | --- |
| `pw-source-export` | PW-05 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Chrome, work profile, one part page per source (D-PW-007).<br>• The source Select above the steps, Move then Clean up<br>• A "!" line first: plain text, a folder not synced or backed up<br>• Help: what the export leaves out<br>• The steps for this browser on Linux, opening its export page; I exported it |
| `pw-source-export-phone` | PW-05, PW-02 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | An iPhone source.<br>• Help: most phones cannot export a file<br>• Through a desktop browser's sync, or with the manager's phone app |
| `pw-source-bring` | PW-06 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Bring the export in, optional, with Skip it.<br>• Help: read once while open; not moved, copied, or kept<br>• What it keeps and what it never keeps<br>• Choose the export file, or several |
| `pw-source-bring-read` | PW-06 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | After the read.<br>• Entries, sites, no username, shared groups, no address<br>• Kept on this computer, and not kept<br>• Android apps and Firefox HTTP sign-ins named |
| `pw-source-bring-refused` | PW-06 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | A file that is not a known export.<br>• A "!" line names the three shapes, and that nothing was kept |
| `pw-source-bring-several` | PW-06 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Three files for three sources, one refused.<br>• A table of each file, its counts, and Read or Left out<br>• The left-out file named, with the row whose quote never closes<br>• Shared passwords found among the two read |
| `pw-source-import` | PW-07 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Import into Bitwarden.<br>• Help: importing twice makes duplicates<br>• A guide for this file into this manager, and how to undo<br>• I imported it |
| `pw-source-check` | PW-08 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Check it landed, counts match.<br>• The export's count beside the count typed from Bitwarden |
| `pw-source-check-differs` | PW-08 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Counts differ, 11 fewer.<br>• The usual reasons<br>• Sites in more than one source, to tidy in Bitwarden<br>• Mark checked anyway; the difference stays on the source |
| `pw-source-passkeys` | PW-09 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Passkeys for Chrome.<br>• A guide to see them, then move them app to app, or per site<br>• Moved, None to move, or Left for later<br>• Left for later blocks the remove step |
| `pw-source-delete` | PW-10 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Delete the export, put first by the overview.<br>• A "!" line: the file is still there<br>• Help: this one file, without the trash, and not a secure wipe<br>• Sync and backup copies are deleted there<br>• Delete the file, or I deleted it myself |
| `pw-source-delete-confirm` | PW-10 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | The delete confirmation.<br>• The file and its folder, deleted without the trash<br>• Copies elsewhere are not deleted |
| `pw-source-delete-gone` | PW-10 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | The file moved or changed.<br>• Nothing was deleted, and what to do instead |

## Two-factor codes

| Frame | Stories | Reach | Shows |
| --- | --- | --- | --- |
| `pw-codes-batch` | PW-12 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Google Authenticator's codes by QR.<br>• Help: Crosslink never reads a code or a QR<br>• The transfer steps, and both counts typed<br>• 2 fewer arrived: name the accounts that did not move, for the site-by-site list<br>• Mark codes moved |
| `pw-codes-sites` | PW-13 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Authy, site by site, 6 of 14 left (D-PW-012).<br>• The five steps once<br>• A table of accounts, each with a status Select<br>• A settings link where the shipped list has one<br>• Add an account by the name Authy shows |

## Clean up

| Frame | Stories | Reach | Shows |
| --- | --- | --- | --- |
| `pw-source-behind` | PW-14 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | What stays behind for Chrome, work profile.<br>• Passkeys with their status, payment cards, and addresses<br>• Where to see each, and what you did |
| `pw-source-sso` | PW-15 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Sites signed in with another account.<br>• Help: these are in no export<br>• Each provider's list of connected sites<br>• Add by name with its provider; 2 added |
| `pw-source-remove-waiting` | PW-16 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Remove from the browser before its checks.<br>• A Placeholder says what is missing, with Go to Delete the export<br>• Each check and its state<br>• The steps drawn scrolled to the open one |
| `pw-source-remove` | PW-16 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Chrome, personal, ready to remove.<br>• "!" lines: not Delete browsing data; other devices lose them too<br>• Chrome's own delete, then turning off its offer to save<br>• Mark removed |
| `pw-codes-cloud` | PW-17 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | End Authy's cloud once every site has the new app.<br>• Keep the app until each new code has worked<br>• Tokens, backups and devices, then the account, in that order |
| `pw-codes-cloud-counts` | PW-17 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Google Authenticator's counts differed.<br>• A confirmation before the step opens, with Go to Site by site |

## Strengthen

| Frame | Stories | Reach | Shows |
| --- | --- | --- | --- |
| `pw-sites` | PW-18, PW-19 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Uplink's checklist shape (D-PW-011).<br>• Help: never held a password; the manager's own report finds weak ones<br>• Progress and counts<br>• Sites by kind, then Starred, then the rest; search and filters; Add a site<br>• Quillon Bank on Change the password<br>• The other sites in its group, a guide, and its statuses |
| `pw-sites-twofa` | PW-20 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Fjordlys Mail on Two-factor.<br>• Its settings link and checked date<br>• What it supports, and where codes and passkeys go |
| `pw-sites-close` | PW-21 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | Bright Kettle on Close the account.<br>• Delete it from the manager only after closing<br>• Send to Downlink, name and host only |
| `pw-sites-add` | PW-22 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | A site added by hand.<br>• The address field above the list<br>• The added site, marked as added by you |
| `pw-sites-newer` | PW-23 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | After a newer export.<br>• 12 new sites joined; stars and statuses kept<br>• Shared passwords worked out again for that source only |
| `pw-sites-none` | PW-18 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | No sites yet.<br>• An empty Placeholder says how the list fills, with Add a site |

## With the assistant

| Frame | Stories | Reach | Shows |
| --- | --- | --- | --- |
| `pw-source-export-ai` | PW-24 | `none, CH-97: no Crosslink code yet; Step 3 splits the build into chunks` | The export step with the assistant open.<br>• An answer about synced folders, from the step's help and guide<br>• Sent: the step's name, help, and guide<br>• Never a source, file, site, or count |
