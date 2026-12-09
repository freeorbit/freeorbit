# App screens

Frames in [docs/design/frames/app](../../design/frames/app), drawn to the [design system](../../design/design-system.md). Each one is 1280 by 800, with the shell sidebar on the left. AI is off in every frame except `app-settings-ai-download` and `app-confirm-cloud`, which are the opt-in path. See [design frames](../../design/frames.md). The rendered PNGs are in [docs/design/review/app](../../design/review/app). The [storyboard](../../design/review/app/storyboard.md) shows the PNGs in the order of this list.

The open plugin (APP-10) and the assistant panel (APP-15, APP-16, APP-29 to APP-31) are drawn in the plugin's section, as `gm-overview`, the `gm-ai-` frames, and the `-ai` frames. The app does not have a separate workspace frame.

## Catalog

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-privacy` | APP-01, APP-02, APP-21 | `first-run` | First run, one full screen, no shell.<br>• Four promises, then "Continue" to the setup (APP-46)<br>• A "Restore from a backup" link<br>• The same promise opens again from Settings; no model prompt |
| `app-launch` | APP-21 | cannot: the load ends inside the 300 ms the Placeholder waits | Launch while the app's state loads, with no shell.<br>• A loading Placeholder: "Opening Freeorbit…" (39c) |
| `app-catalog-install` | APP-03, APP-04 | `fresh › go #/catalog` | Catalog with nothing installed.<br>• Built in: Uplink, selected, and Downlink, each "Not installed"; then Coming later<br>• Detail: description, and the Built in, version, and Works without AI pills<br>• "What it will use": each line's reach, a Decline button, and its word<br>• Install and Not now; installing does not turn the assistant on |
| `app-catalog` | APP-09, APP-11 | `gmail-fresh › go #/catalog` | Catalog with Uplink installed.<br>• Installed lists Uplink, then Built in lists Downlink<br>• Detail: description and pills, a "Your move" row with Open<br>• "What it will use" with its words and no Decline<br>• "Tools it can use" with Ask each time<br>• Turn off, which hides it and keeps the data, and Uninstall |
| `app-support-card` | APP-47 | `app-support-due › go #/catalog` | The yearly support card in the sidebar, above Settings, on any page.<br>• Support Freeorbit opens Settings, About, Support<br>• Not now, I already gave |
| `app-support-rail` | APP-47 | `app-support-due › go #/catalog › click "Collapse the sidebar"` | The folded sidebar: the card is its heart alone.<br>• Clicking it is Support Freeorbit |
| `app-catalog-rail` | APP-25 | `gmail-fresh › go #/catalog › click "Collapse the sidebar"` | The sidebar collapsed to its rail (APP-25.10, D-DS-181).<br>• The app icon, then each place's icon in a square, Catalog framed as selected<br>• The Expand button first in the status bar<br>• The page takes the room the names gave up |
| `app-catalog-off` | APP-06 | `gmail-fresh › go #/catalog › click "Turn off"` | Plugin turned off.<br>• The sidebar says none turned on<br>• The row says turned off and the data is kept, with an Off pill<br>• "Your data is kept" with Turn on, then "While it is off"<br>• Delete data and Uninstall; deleting does not touch Gmail |
| `app-resume` | APP-11 | `app-uplink-mid-step` | Launch with two journeys paused (APP-11.4).<br>• "Continue your move?" for Uplink, used last, with where it was left<br>• Resume and Not now<br>• Also paused: Downlink, with Resume this instead<br>• A plugin that is off: Turn on and resume (APP-11.5)<br>• One waiting on a new line: Review in the catalog |
| `app-confirm-uninstall` | APP-07 | `gmail-fresh › go #/catalog › click Uninstall` | Dialog over the catalog. Keep my data (default) or Delete my data too. Cancel, or Uninstall. |
| `app-confirm-delete-data` | APP-08 | `gmail-fresh › go #/catalog › click "Turn off" › click "Delete data"` | Dialog over the catalog: what is deleted from this computer, and what is not.<br>• The plugin supplies the lines; this frame shows Uplink's<br>• The checklist, mail headers, Gmail itself, the new provider, backup files<br>• Cancel, or Delete data |
| `app-catalog-tools` | APP-33 | `gmail-model-remote › go #/catalog › click "Tool for Search the web" › click web_search › click "Tool for Read a web page" › click fetch_page › click "Read a web page" › click Allow` | Chunk 25: `app-catalog` with the assistant on.<br>• "Tools it can use": Search the web on Ask each time<br>• Read a web page on Allow<br>• Each says which tool it uses and where |
| `app-catalog-new-permission` | APP-05 | `gmail-update-asks-more › go #/catalog` | After an update, the plugin is off until the user decides. The new line, then Accept and turn on, or Keep it off. |
| `app-not-found` | APP-10 | `gmail-fresh › go #/plugins/uplinks` | An address with no plugin behind it.<br>• A failed Placeholder: "No plugin called uplinks", and where to pick one<br>• No Try again, since nothing can load (39c) |

## First-run setup

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-setup-look` | APP-46, APP-22, APP-39 | `app-setup-look › go #/setup` | Setup, step 1 of 4, after the privacy promise, no shell.<br>• Look cards, Theme, and Accent, as in Settings<br>• Next; Skip setup keeps the defaults |
| `app-setup-look-breeze` | APP-46, APP-39 | `app-setup-look › go #/setup › click Breeze` | Step 1 with Breeze picked.<br>• The page is already drawn in Breeze<br>• So the choice shows as it is made |
| `app-setup-comfort` | APP-46, APP-26 | `app-setup-comfort › go #/setup` | Step 2: Text size, Density, Reduce motion, and the title bar, with Settings' own note.<br>• Switched on, it says it shows from the next launch<br>• Next, Back, Skip setup |
| `app-setup-updates` | APP-46, APP-20, APP-01 | `app-setup-updates › go #/setup` | Step 3: Check when the app opens, off.<br>• What a check sends, in plain words<br>• Off, the app makes no connection of its own |
| `app-setup-assistant` | APP-46, APP-02 | `app-setup-assistant › go #/setup` | Step 4: the assistant is off, and where to turn it on.<br>• No model or sign-in<br>• Finish opens the catalog; Back, and no Skip setup |
| `app-setup-assistant-restart` | APP-46 | `app-setup-comfort › go #/setup › click "Use the system title bar" › click Next › click Next` | Step 4 after choosing the system title bar.<br>• Finish and restart, or Finish, restart later |

## Settings

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-settings` | APP-45, APP-01, APP-11, APP-46 | `gmail-fresh › go #/settings` | Settings opens on General (D-DS-177).<br>• The six sections on the left, General picked<br>• Privacy: Read again (APP-01); First-run setup: Run setup again (APP-46)<br>• Opening the app: When a move is paused, Ask me (APP-11.6) |
| `app-settings-appearance` | APP-22, APP-26, APP-39 | `gmail-fresh › go #/settings/appearance` | The Appearance section, in three groups, every row in view.<br>• Look and colour: Look first, as cards with a picture each (APP-39)<br>• Then Theme, the accent swatches, Scheme, Nebula, and Solid panels, off (APP-26.15)<br>• Text and layout: Density, Font, Text size, Corners (APP-26)<br>• Window and motion: Reduce motion, off (APP-26.14)<br>• Then Use the system title bar, off (APP-39.14)<br>• Each with its default selected, and Reset to defaults |
| `app-settings-solid` | APP-26 | `gmail-fresh › go #/settings/appearance › click Solid panels` | The Appearance section with Solid panels on, drawn in it (D-DS-213).<br>• No sky: the page one plain colour<br>• Sidebar, page head, and status bar a shade off the page, with no blur<br>• Panels and groups opaque; every piece where it is with glass |
| `app-settings-about` | APP-45, APP-19, APP-47 | `gmail-fresh › go #/settings/about` | The About section.<br>• The licence, and freeorbit.org, Source code, Report a problem, each opening the browser<br>• Support: the three links, Ask once a year on, I already gave (APP-47)<br>• Advanced, with no settings yet (APP-19) |
| `app-settings-about-given` | APP-47 | `app-support-given › go #/settings/about` | Support after I already gave.<br>• A thank-you line, with Undo |
| `app-settings-custom` | APP-26, APP-39 | `gmail-fresh › go #/settings/appearance › click Breeze › click Sage in Scheme › click Compact › click Large › click Round` | The same page with other choices, drawn in them, so the effect of each shows.<br>• The Breeze look, Sage, Compact, Large text, and Round corners<br>• Solid panels stays off, its note saying Breeze has no glass (D-DS-214) |
| `app-settings-app-menu` | APP-48 | `cannot: only an AppImage shows the row; checked by hand in the GNOME VM (CH-73)` | General, run from an AppImage, not yet in the app menu.<br>• App menu: Add to the app menu, under Opening the app<br>• The note says what is written, and that nothing is until asked |
| `app-settings-app-menu-added` | APP-48 | `cannot: only an AppImage shows the row; checked by hand in the GNOME VM (CH-73)` | After Add.<br>• In the app menu, done, with Remove<br>• The note names the AppImage it starts, and to remove it before deleting |
| `app-settings-app-menu-moved` | APP-48 | `cannot: only an AppImage shows the row; checked by hand in the GNOME VM (CH-73)` | The AppImage moved since the entry was added.<br>• Points at an old place, waiting, with Update and Remove<br>• The note names the old place |

## Assistant

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-settings-ai-none` | APP-12, APP-13, APP-17 | `gmail-ask-why-no-model › go #/settings/assistant` | Assistant on, and no model found.<br>• Ollama is not answering at the address, with Check again<br>• The Download row picks a size<br>• It says the memory needed and where the files come from |
| `app-settings-ai-download` | APP-13 | `gmail-model-download-ready › go #/settings/assistant › click Download › until 42%` | Assistant turned on, model download at 42% with Cancel. The status bar shows the download. |
| `app-settings-ai-retry` | APP-13 | `cannot: a failed check, and memory and disk short of the model, come from the machine, not a scenario` | The Download row after a file failed its check (APP-13.10): Try again, the refusal in red, and both warnings, memory and disk, in its note. Drawn from the app (D-APP-062). |
| `app-settings-ai-local` | APP-13, APP-17 | `gmail-model-local › go #/settings/assistant` | The downloaded model in the Model list, answering on this computer, with Remove. |
| `app-settings-ai-ollama` | APP-12, APP-17 | `gmail-ask-providers › go #/settings/assistant` | Assistant on, with Ollama found on this computer.<br>• The Model list shows its models<br>• The choice is the default for every plugin<br>• Check again, and the Ollama address marked Advanced |
| `app-settings-ai-remote` | APP-17 | `gmail-model-remote › go #/settings/assistant` | Ollama at another address. Where it runs says Another computer, and says what goes there. |
| `app-settings-ai-cloud-setup` | APP-14 | `gmail-ask-providers › go #/settings/assistant › type "Service address" https://api.example.com › type "Cloud model" example-large › type "API key" test-cloud-key-0001 › show Assistant` | The local assistant as it was, and a Cloud service group with the address, model, API key, and Connect. Other groups are left out, so the two show. |
| `app-settings-ai-cloud` | APP-14 | `gmail-model-cloud › go #/settings/assistant` | Connected beside local. The local model is still in use, and the key is in the keychain, with Remove. |
| `app-settings-ai-cloud-default` | APP-14, APP-17 | `gmail-model-cloud-default › go #/settings/assistant` | The cloud model chosen as the default. Where it runs says In the cloud, and says what goes there. |
| `app-confirm-cloud` | APP-14 | `gmail-model-cloud › go #/settings/assistant › click gemma3:4b › click "stand-in-cloud (cloud)"` | Dialog over settings or the panel, when a model at an address is first chosen.<br>• What is asked, and what a button adds, leaves for that address<br>• Stay on this computer is the main action |
| `app-settings-ai-claude` | APP-44 | `app-claude › go #/settings/assistant` | Claude connected, between Assistant and Cloud service.<br>• Where it runs is text, and the Model list includes Claude<br>• One fixed model, and the key in the keychain, with Remove<br>• Web tools run at Anthropic, for a plugin's buttons only<br>• Spend by local month, part marked an estimate<br>• The Claude console is the true bill |
| `app-settings-ai-claude-setup` | APP-44 | `app-claude › go #/settings/assistant › click "Remove Claude key"` | Claude not connected: the API key field and Connect.<br>• What the web tools do<br>• Spend from before, kept after the key was removed |
| `app-confirm-claude` | APP-44, APP-14 | `app-claude › go #/settings/assistant › click "Remove Claude key" › type "Claude API key" APPCANARY-key-0004 › click Connect` | Connect Claude: the confirmation with the key field.<br>• What leaves the computer, and that Claude picks its pages<br>• One test message; the cost is on the Claude account<br>• Not now, and Connect Claude |
| `app-confirm-claude-refused` | APP-44 | `app-claude › go #/settings/assistant › click "Remove Claude key" › type "Claude API key" APPCANARY-wrong-0004 › click Connect › click "Connect Claude"` | Connect Claude after Claude refused the key.<br>• Claude's own words, with no part of the key<br>• Nothing was saved; Try again |
| `app-settings-tool-empty` | APP-32 | `gmail-model-local › go #/settings/assistant › show Advanced` | Advanced with nothing connected, and Connect, below the Claude and Cloud service groups. |
| `app-settings-tool` | APP-32 | `gmail-model-remote › go #/settings/assistant › show Advanced` | Chunk 25: Advanced with two tool servers connected, one on another computer.<br>• Each has its address as plain text, its tool count, Check again, and Remove<br>• A field to add another<br>• Scrolled to the foot, under the Claude and Cloud service groups |

## Data and updates

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-backup` | APP-21 | `gmail-fresh › go #/settings/data › click "Back up now" › type Passphrase dlph-test-passphrase › type Again dlph-test-passphrase` | Dialog over settings. A passphrase entered twice, what the backup holds and leaves out, and that a lost passphrase cannot be recovered. Cancel, or Choose where to save. |
| `app-restore` | APP-21 | `backup-to-restore › go #/settings/data › eval "window.__freeorbitPickStub = { file: '/tmp/freeorbit-agent/data/org.freeorbit.desktop/test-backup.age' }" › click Restore › click Choose › type Passphrase dlph-test-passphrase` | Dialog over settings, also opened from first run. The picked file, its passphrase, and what it replaces. Cancel, or Restore. On a fresh install the replace warning is left out. |
| `app-restore-done` | APP-21 | `restored` | Dialog after the restart. The journey is back, and which accounts to reconnect. |
| `app-move-folder` | APP-18 | `gmail-fresh › go #/settings/data › eval "window.__freeorbitPickStub = { folder: '/tmp/freeorbit-agent/moved-here' }" › click Change` | Dialog over settings. From and to, then what happens: jobs pause, the app restarts, the old folder is deleted. Cancel, or Move. |
| `app-use-folder` | APP-18 | `app-other-folder › go #/settings/data › eval "window.__freeorbitPickStub = { folder: '/tmp/freeorbit-agent/data/org.freeorbit.desktop/other/Freeorbit' }" › click Change` | Dialog over settings when the picked folder already holds Freeorbit data (APP-18.7): nothing is copied over it; Use this folder restarts on it. Drawn from the app (D-APP-062). |
| `app-settings-sign-ins` | APP-49 | `app-sign-ins › go #/settings/data` | Settings, Data with a Sign-ins group.<br>• Saved sign-ins: how many, and Remove all<br>• The note says to remove them before uninstalling |
| `app-confirm-sign-ins` | APP-49 | `app-sign-ins › go #/settings/data › click "Remove all"` | Remove all's confirm.<br>• Each sign-in by name, and what stops working<br>• What is kept<br>• Remove sign-ins, as a danger button |
| `app-settings-sign-ins-none` | APP-49 | `gmail-fresh › go #/settings/data` | Nothing saved.<br>• None saved, and Remove all is off |
| `app-settings-sign-ins-refused` | APP-49 | `cannot: a scenario cannot make the keychain refuse; shown by a_sign_in_the_keychain_keeps_is_named_and_the_rest_go` | After Remove all, the keychain kept one.<br>• 1 not removed, failed<br>• The note names it, says what to do, and that the others went |
| `app-folder-missing` | APP-18 | `folder-missing` | Full screen, no shell. The folder the app expected is not there. Try again, or Use another folder. |
| `app-launch-failed` | APP-18 | cannot: a data folder that is there and cannot be read comes from the machine, not a scenario | Launch when the app cannot read its data, with no shell.<br>• A failed Placeholder: what failed, the reason, and Try again (39c) |
| `app-settings-update` | APP-20 | `update-ready › go #/settings/updates › click "Check now" › until "is ready"` | The Updates group with a version ready, what it changes, and Install. |
| `app-confirm-update` | APP-20 | `gmail-gtab-update-ready › go #/plugins/uplink/accounts › click Guides › click "Fetch" › click "Fetch 41 guides" in "Fetch guides for 32 services?" › until "of 32 done" › go #/settings/updates › click "Check now" › until "is ready" › click "Install"` | Dialog over settings, with a job running.<br>• What pauses, the signature check, the restart, and a plugin needing an answer<br>• "Running now" lists every running job's title, from any plugin<br>• The app names no plugin itself<br>• With nothing running, that line goes and the button says Install<br>• Not now, or Pause and install |

## Hand-over

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-handover` | APP-37, GM-33, DR-05 | `gmail-updates-downlink-on › go #/plugins/uplink/accounts › click "Send to Downlink"` | Dialog over Uplink's Accounts, with the Uplink and Downlink icons and an arrow.<br>• Send services to Downlink: a copy of what is ticked, once<br>• Neither plugin reads the other<br>• Every service in a scrolling list: name, domains, checkbox, and a ticked count<br>• Two skipped in Uplink are unticked; one the user added has no domain<br>• Only what is shown goes, and nothing leaves the computer<br>• Cancel and "Send 11 services" |
| `app-handover-sent` | APP-37, GM-33 | `gmail-updates-downlink-on › go #/plugins/uplink/accounts › click "Send to Downlink" › click "Send 11 services"` | Uplink's Accounts after a send.<br>• Under the tabs: 11 services sent to Downlink on 4 Nov<br>• Names and domains only; Downlink shows which were new<br>• Open Downlink, and the checklist unchanged |
| `app-handover-loading` | APP-37 | cannot: the list loads inside the 300 ms the Placeholder waits | The hand-over dialog while its list loads.<br>• A loading Placeholder in the dialog's body; Send waits (39c) |

## Gallery

Every piece in every form and state, on a screen only a debug build has (D-DS-111). These frames are generated: change `apps/desktop/src/gallery`, then run `pnpm design:pieces`. A new sheet there gets its row here.

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-gallery-buttons` | none | `gmail-fresh › go #/gallery/buttons` | Buttons, in every form and state. |
| `app-gallery-buttons-more` | none | `gmail-fresh › go #/gallery/buttons-more` | Buttons, more forms, in every form and state. |
| `app-gallery-button-sizes` | none | `gmail-fresh › go #/gallery/button-sizes` | Button sizes and rows, in every form and state. |
| `app-gallery-fields` | none | `gmail-fresh › go #/gallery/fields` | Fields, in every form and state. |
| `app-gallery-search-and-rows` | none | `gmail-fresh › go #/gallery/search-and-rows` | Search and form rows, in every form and state. |
| `app-gallery-dates` | none | `gmail-fresh › go #/gallery/dates` | Dates, in every form and state. |
| `app-gallery-calendar` | none | `gmail-fresh › go #/gallery/calendar` | The calendar, in every form and state. |
| `app-gallery-select` | none | `gmail-fresh › go #/gallery/select` | Select, in every form and state. |
| `app-gallery-select-open` | none | `gmail-fresh › go #/gallery/select-open` | Select, open, in every form and state. |
| `app-gallery-ticks` | none | `gmail-fresh › go #/gallery/ticks` | Tick boxes and radios, in every form and state. |
| `app-gallery-cards` | none | `gmail-fresh › go #/gallery/cards` | Cards and joined buttons, in every form and state. |
| `app-gallery-switch` | none | `gmail-fresh › go #/gallery/switch` | Switch and Menu, in every form and state. |
| `app-gallery-status` | none | `gmail-fresh › go #/gallery/status` | Status, pills, and progress, in every form and state. |
| `app-gallery-lines` | none | `gmail-fresh › go #/gallery/lines` | Help and lines, in every form and state. |
| `app-gallery-placeholder` | none | `gmail-fresh › go #/gallery/placeholder` | Placeholder, in every form and state. |
| `app-gallery-dialog` | none | `gmail-fresh › go #/gallery/dialog` | Confirm dialog, in every form and state. |
| `app-gallery-steps` | none | `gmail-fresh › go #/gallery/steps` | Numbered steps and consequence lists, in every form. |
| `app-gallery-icons` | none | `gmail-fresh › go #/gallery/icons` | Icons and small parts, in every form and state. |
| `app-gallery-links` | none | `gmail-fresh › go #/gallery/links` | Links and tooltips, in every form and state. |
| `app-gallery-rows` | none | `gmail-fresh › go #/gallery/rows` | Selectable rows, in every form and state. |
| `app-gallery-groups` | none | `gmail-fresh › go #/gallery/groups` | List groups, in every form and state. |
| `app-gallery-info-lists` | none | `gmail-fresh › go #/gallery/info-lists` | Info lists, in every form and state. |
| `app-gallery-release-notes` | none | `gmail-fresh › go #/gallery/release-notes` | Release notes, short, scrolling, and with no markup. |
| `app-gallery-tables` | none | `gmail-fresh › go #/gallery/tables` | Tables, in every form and state. |
| `app-gallery-guide` | none | `gmail-fresh › go #/gallery/guide` | Guide, in every form and state. |
| `app-gallery-guide-tabs` | none | `gmail-fresh › go #/gallery/guide-tabs` | Guide tabs, in every form and state. |
| `app-gallery-overview` | none | `gmail-fresh › go #/gallery/overview` | Overview blocks, in every form and state. |
| `app-gallery-reply` | none | `gmail-fresh › go #/gallery/reply` | Reply, in every form and state. |
| `app-gallery-boxes` | none | `gmail-fresh › go #/gallery/boxes` | Boxes, in every form and state. |
| `app-gallery-group-boxes` | none | `gmail-fresh › go #/gallery/group-boxes` | Group boxes, in every form and state. |
| `app-gallery-headers` | none | `gmail-fresh › go #/gallery/headers` | Headers, in every form and state. |
| `app-gallery-tabs` | none | `gmail-fresh › go #/gallery/tabs` | Page tabs, in every form and state. |
| `app-gallery-part` | none | `gmail-fresh › go #/gallery/part` | Part page, in every form and state. |
| `app-gallery-panes` | none | `gmail-fresh › go #/gallery/panes` | Panes, in every form and state. |
| `app-gallery-frames` | none | `gmail-fresh › go #/gallery/frames` | Grids and feet, in every form and state. |
| `app-gallery-assistant` | none | `gmail-fresh › go #/gallery/assistant` | Assistant: the conversation, in every form and state. |
| `app-gallery-assistant-proposal` | none | `gmail-fresh › go #/gallery/assistant-proposal` | Assistant: a proposal, in every form and state. |
| `app-gallery-assistant-parts` | none | `gmail-fresh › go #/gallery/assistant-parts` | Assistant: the parts, in every form and state. |
| `app-gallery-assistant-ask` | none | `gmail-fresh › go #/gallery/assistant-ask` | Assistant: asking, in every form and state. |

## Screens with no frame

Test states that no frame draws, checked for faults: anything cut off, squeezed, or out of view. Each is compared with its last accepted pictures, since there is no frame to compare with. 38i draws the resume offer from the app (D-APP-062).

| Screen | Reach | What it shows |
| --- | --- | --- |
| `app-small` | `app-small` | Launch with two paused journeys: the resume offer for Downlink, used last, with Uplink listed under Also paused (APP-11.4). |
| `app-paused-off` | `app-paused-off` | The resume offer for Uplink, turned off: Turn on and resume, with Downlink listed (APP-11.5). |
| `app-paused-waiting` | `app-paused-waiting` | The resume offer for Uplink, waiting on a new line: Review in the catalog (APP-11.5). |
| `app-look-system-bar` | `app-look-system-bar › go #/settings/appearance › show Window and motion` | Appearance after a relaunch with Use the system title bar on: the system's frame drawn, no window buttons in the header, the switch on with no Restart now (APP-39.14, APP-39.16). |
| `app-paused-uninstalled` | `app-paused-uninstalled` | Uplink uninstalled with its data kept: the resume offer is for Downlink only (APP-11.5). |
| `app-paused-resume` | `app-paused-resume` | Resume chosen in Settings: launch opens Uplink's Accounts with no question (APP-11.6). |
| `app-paused-catalog` | `app-paused-catalog` | Go to the catalog chosen in Settings: launch opens the catalog, the moves kept (APP-11.6). |
| `app-paused-off-resume` | `app-paused-off-resume` | Resume chosen, Uplink turned off: launch still shows the offer, with Turn on and resume (APP-11.6). |
| `app-paused-waiting-resume` | `app-paused-waiting-resume` | Resume chosen, Uplink waiting on a new line: launch still shows the offer, with Review in the catalog (APP-11.6). |
| `app-downlink-listed` | `app-downlink-listed › go #/catalog` | The catalog with Downlink listed, not installed, after its data was deleted. |
| `app-uplink-off` | `app-uplink-off › go #/catalog` | The catalog with Uplink turned off and its data kept. |
| `app-uplink-kept` | `app-uplink-kept › go #/catalog` | The catalog with Uplink uninstalled and its data kept. |
| `app-ai-on-no-model` | `app-ai-on-no-model › go #/settings/assistant` | Settings with the assistant on and no model: the Download row for the stand-in's models, and Ollama not answering. |
| `app-model-partial` | `app-model-partial › go #/settings/assistant` | Settings after a model download was paused partway: at launch it carries on from the part, so the Model row shows Downloading with Cancel. |
| `app-ai-local` | `app-ai-local › go #/settings/assistant` | Settings with the stand-in's model downloaded and in use on this computer. |
| `app-ai-cloud` | `app-ai-cloud › go #/settings/assistant` | Settings with a cloud service connected beside the local model, not yet confirmed; the key never shown. |
| `app-ollama-remote` | `app-ollama-remote › go #/settings/assistant` | Settings with Ollama on models.lan, another computer on my network, over plain http (D-APP-059). |
| `app-medium` | `app-medium › go #/catalog` | The catalog at app-medium's size: both plugins with their data, three models, and two tool servers. |
| `app-handover-preview` | `app-handover-preview › go #/plugins/uplink/accounts › click "Send to Downlink"` | The hand-over preview from Uplink's 324 services to Downlink: each item and field, ticked to send (APP-37.2). |
| `app-large` | `app-large › go #/settings/data` | Settings at app-large's size: the data folder's size, before a move. |
| `app-moving` | `app-moving › go #/settings/data` | The launch after a move was cut off mid-copy: the old folder in use, the partial copy gone (APP-18.6). |
| `app-folder-missing-disk` | `app-folder-missing` | Full screen, no shell: the second disk the data moved to is unplugged. Try again, or Use another folder. |
| `app-backup-made` | `app-backup-made › go #/settings/data` | Settings with a backup made today: Last backed up, and Restore. |
| `app-guide-open` | `app-guide-open › go #/plugins/uplink/accounts › click Checklist › click Etsy › click "Close my shop"` | Etsy's guide on my own task: the https and mailto buttons, and the http address as text (APP-24.10). |
| `app-help-hidden` | `app-help-hidden › go #/plugins/uplink/accounts › click Checklist` | The checklist with its help hidden; the Scan tab and other steps keep theirs (APP-23). |
