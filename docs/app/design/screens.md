# App screens

Frames in [docs/design/frames/app](../../design/frames/app), drawn to the [design system](../../design/design-system.md). Each one is 1280 by 800, with the shell sidebar on the left. AI is off in every frame except `app-settings-ai-download` and `app-confirm-cloud`, which are the opt-in path. See [design frames](../../design/frames.md). The rendered PNGs are in [docs/design/review/app](../../design/review/app). The [storyboard](../../design/review/app/storyboard.md) shows the PNGs in the order of this list.

The open plugin (APP-10) and the assistant panel (APP-15, APP-16, APP-29 to APP-31) are drawn in the plugin's section, as `gm-overview`, the `gm-ai-` frames, and the `-ai` frames. The app does not have a separate workspace frame.

## Catalog

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-privacy` | APP-01, APP-02, APP-21 | `first-run` | First run, one full screen, no shell. Four promises, then "Continue to the catalog", and a "Restore from a backup" link. The same promise opens again from Settings. No model prompt. |
| `app-catalog-install` | APP-03, APP-04 | `fresh › go #/catalog` | Catalog with nothing installed. Built in lists Uplink, selected, and Downlink, each "Not installed", then Coming later. The detail gives the description, the Built in, version, and Works without AI pills, and "What it will use": each line with what it reaches, a Decline button, and its word (Read-only, Can change, When you enter it, Local, Optional). Install, Not now, and that installing does not turn the assistant on. |
| `app-catalog` | APP-09, APP-11 | `gmail-fresh › go #/catalog` | Catalog with Uplink installed. Installed lists Uplink, then Built in lists Downlink. The detail gives the description and pills, a "Your move" row with Open, "What it will use" with its words and no Decline, and "Tools it can use" with Ask each time. Turn off, a line that it hides the plugin and keeps the data, and Uninstall. |
| `app-catalog-off` | APP-06 | `gmail-fresh › go #/catalog › click "Turn off"` | Plugin turned off. The sidebar says none turned on. The row says turned off and that the data is kept, with an Off pill. "Your data is kept" with Turn on, then "While it is off": reads a Takeout archive, shows in the sidebar, and saved on this computer, kept. Delete data and Uninstall, with a line that deleting does not touch Gmail. |
| `app-confirm-uninstall` | APP-07 | `gmail-fresh › go #/catalog › click Uninstall` | Dialog over the catalog. Keep my data (default) or Delete my data too. Cancel, or Uninstall. |
| `app-confirm-delete-data` | APP-08 | `gmail-fresh › go #/catalog › click "Turn off" › click "Delete data"` | Dialog over the catalog. What is deleted from this computer and what is not. The plugin supplies the lines. This frame shows Uplink's: the checklist, mail headers, Gmail itself, the new provider, and backup files. Cancel, or Delete data. |
| `app-catalog-tools` | APP-33 | `gmail-ai-on-checklist › go #/catalog` | Chunk 25. `app-catalog` with the assistant on. "Tools it can use": Search the web on Ask each time and Read a web page on Allow, each saying which tool it uses and where. |
| `app-catalog-new-permission` | APP-05 | `gmail-update-asks-more › go #/catalog` | After an update, the plugin is off until the user decides. The new line, then Accept and turn on, or Keep it off. |

## Settings

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-settings` | APP-12, APP-17, APP-18, APP-19, APP-20, APP-21, APP-22, APP-26 | `gmail-fresh › go #/settings` | One centered column of group boxes in the System Settings form layout: Privacy, Storage and backup, Updates, Appearance, Assistant (off), and Advanced. Appearance holds Theme (Light, Dark), the accent swatches named beside them, then APP-26: Scheme (Breeze, Sage), Density (Comfortable, Compact), Font (Noto Sans, System font), Text size (Small, Normal, Large), and Corners (Square, Breeze, Round), each a segmented button with the default selected, and Reset to defaults. Advanced says there are no advanced settings yet. Drawn for chunk 21. |
| `app-settings-custom` | APP-26 | `gmail-fresh › go #/settings › click Sage in Scheme › click Compact › click Large › click Round` | The same page with Sage, Compact, Large text, and Round corners chosen, drawn in them, so the effect of each choice shows. |

## Assistant

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-settings-ai-none` | APP-12, APP-13, APP-17 | `gmail-ai-on-checklist › go #/settings` | Assistant on, and no model found. Says Ollama is not answering at the address, with Check again. The Download row picks a size, and says the memory it needs and where the files come from. |
| `app-settings-ai-download` | APP-13 | `gmail-model-download-ready › go #/settings › show Assistant › click Download › until 42%` | Assistant turned on, model download at 42% with Cancel. The status bar shows the download. |
| `app-settings-ai-local` | APP-13, APP-17 | `gmail-model-local › go #/settings › show Assistant` | The downloaded model in the Model list, answering on this computer, with Remove. |
| `app-settings-ai-ollama` | APP-12, APP-17 | `gmail-model-providers › go #/settings` | Assistant on, with Ollama found on this computer. The Model list shows its models, and the choice is the default for every plugin. Check again, and the Ollama address marked Advanced. |
| `app-settings-ai-remote` | APP-17 | `gmail-model-remote › go #/settings › show Assistant` | Ollama at another address. Where it runs says Another computer, and says what goes there. |
| `app-settings-ai-cloud-setup` | APP-14 | `gmail-model-providers › go #/settings › show Assistant` | The local assistant as it was, and a Cloud service group with the address, model, API key, and Connect. Other groups are left out, so the two show. |
| `app-settings-ai-cloud` | APP-14 | `gmail-model-cloud › go #/settings › show Assistant` | Connected beside local. The local model is still in use, and the key is in the keychain, with Remove. |
| `app-settings-ai-cloud-default` | APP-14, APP-17 | `gmail-model-cloud-default › go #/settings › show Assistant` | The cloud model chosen as the default. Where it runs says In the cloud, and says what goes there. |
| `app-confirm-cloud` | APP-14 | `gmail-model-cloud › go #/settings › show Assistant › click gemma3:4b › click "stand-in-cloud (cloud)"` | Dialog over settings or the panel, the first time a model at an address is chosen. What is asked, and what a button adds, leaves this computer for that address. Stay on this computer is the main action. |
| `app-settings-tool-empty` | APP-32 | `gmail-fresh › go #/settings` | Advanced with nothing connected, and Connect. |
| `app-settings-tool` | APP-32 | `gmail-model-remote › go #/settings › show Advanced` | Chunk 25. Advanced with two tool servers connected, one on another computer, and a field to add another. Each has its address, how many tools it has, Check again, and Remove. Other groups are left out, so the group shows. |

## Data and updates

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-backup` | APP-21 | `gmail-fresh › go #/settings › click "Back up now" › type Passphrase dlph-test-passphrase › type Again dlph-test-passphrase` | Dialog over settings. A passphrase entered twice, what the backup holds and leaves out, and that a lost passphrase cannot be recovered. Cancel, or Choose where to save. |
| `app-restore` | APP-21 | `backup-to-restore › go #/settings › eval "window.__freeorbitPickStub = { file: '/tmp/freeorbit-agent/data/org.freeorbit.desktop/test-backup.age' }" › click Restore › click Choose › type Passphrase dlph-test-passphrase` | Dialog over settings, also opened from first run. The picked file, its passphrase, and what it replaces. Cancel, or Restore. On a fresh install the replace warning is left out. |
| `app-restore-done` | APP-21 | `restored` | Dialog after the restart. The journey is back, and which accounts to reconnect. |
| `app-move-folder` | APP-18 | `gmail-fresh › go #/settings › eval "window.__freeorbitPickStub = { folder: '/tmp/freeorbit-agent/moved-here' }" › click Change` | Dialog over settings. From and to, then what happens: jobs pause, the app restarts, the old folder is deleted. Cancel, or Move. |
| `app-folder-missing` | APP-18 | `folder-missing` | Full screen, no shell. The folder the app expected is not there. Try again, or Use another folder. |
| `app-settings-update` | APP-20 | `update-ready › go #/settings › click "Check now" › until "is ready"` | The Updates group with a version ready, what it changes, and Install. |
| `app-confirm-update` | APP-20 | `update-ready › go #/settings › click "Check now" › until "is ready" › click Install` | Dialog over settings, with a job running. What pauses, the signature check, the restart, and a plugin that needs an answer. "Running now" lists the title of every running job, from any plugin, and the app names no plugin itself. With nothing running, that sentence is left out and the main button says Install. Not now, or Pause and install. |

## Hand-over

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `app-handover` | APP-37, GM-33, DR-05 | `gmail-downlink-ready › go #/plugins/uplink/accounts › click "Send to Downlink"` | Dialog over Uplink's Accounts. The Uplink and Downlink icons with an arrow. Send services to Downlink: a copy of what is ticked, once, and neither plugin reads the other. Every service in a scrolling list, with its name and domains and a checkbox, and a count of the ticked ones. Two skipped in Uplink are unticked, and one the user added has no domain. A line says only what is shown goes, nothing else Uplink keeps is sent, and nothing leaves the computer. Cancel and "Send 11 services". |
| `app-handover-sent` | APP-37, GM-33 | `gmail-downlink-ready › go #/plugins/uplink/accounts › click "Send to Downlink" › click "Send 21 services"` | Uplink's Accounts after a send. Under the tabs, a line says 11 services were sent to Downlink on 4 Nov, names and domains only, and that Downlink shows which were new, with Open Downlink. The checklist is unchanged. |
