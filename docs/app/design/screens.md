# App screens

Frames in [docs/design/frames/app](../../design/frames/app), drawn to the [design system](../../design/design-system.md). Each one is 1280 by 800, with the shell sidebar on the left. AI is off in every frame except `app-settings-ai-download` and `app-confirm-cloud`, which are the opt-in path. See [design frames](../../design/frames.md). The rendered PNGs are in [docs/design/review/app](../../design/review/app). The [storyboard](../../design/review/app/storyboard.md) shows the PNGs in the order of this list.

The open plugin (APP-10) and the assistant panel (APP-15, APP-16, APP-29 to APP-31) are drawn in the plugin's section, as `gm-overview`, the `gm-ai-` frames, and the `-ai` frames. The app does not have a separate workspace frame.

| Frame | Stories | What it shows |
| --- | --- | --- |
| `app-privacy` | APP-01, APP-02, APP-21 | First run, one full screen, no shell. Four promises, then "Continue to the catalog", and a "Restore from a backup" link. The same promise opens again from Settings. No model prompt. |
| `app-catalog-install` | APP-03, APP-04 | Catalog with nothing installed. Plugin list on the left. The selected plugin on the right shows what it will use (hosts, accounts, storage, optional AI), with Install and Not now. |
| `app-catalog` | APP-09, APP-11 | Catalog with the plugin installed. "Your move" card with Open as the main action, what it uses, Turn off, and Uninstall in the danger color. |
| `app-catalog-off` | APP-06 | Plugin turned off. "Your data is kept" with Turn on, what still happens while off, then Delete data and Uninstall. |
| `app-confirm-uninstall` | APP-07 | Dialog over the catalog. Keep my data (default) or Delete my data too. Cancel, or Uninstall. |
| `app-confirm-delete-data` | APP-08 | Dialog over the catalog. What is deleted from this computer and what is not. The plugin supplies the lines. This frame shows Uplink's: the checklist, mail headers, Gmail itself, the new provider, and backup files. Cancel, or Delete data. |
| `app-settings` | APP-12, APP-17, APP-18, APP-19, APP-20, APP-21, APP-22, APP-26 | One centered column of group boxes in the System Settings form layout: Privacy, Storage and backup, Updates, Appearance, Assistant (off), and Advanced. Appearance holds Theme (Light, Dark), the accent swatches named beside them, then APP-26: Scheme (Breeze, Sage), Density (Comfortable, Compact), Font (Noto Sans, System font), Text size (Small, Normal, Large), and Corners (Square, Breeze, Round), each a segmented button with the default selected, and Reset to defaults. Advanced says there are no advanced settings yet. Drawn for chunk 21. |
| `app-settings-custom` | APP-26 | The same page with Sage, Compact, Large text, and Round corners chosen, drawn in them, so the effect of each choice shows. |
| `app-settings-ai-download` | APP-13 | Assistant turned on, model download at 42% with Cancel. The status bar shows the download. |
| `app-settings-ai-local` | APP-13, APP-17 | The downloaded model in the Model list, answering on this computer, with Remove. |
| `app-settings-ai-ollama` | APP-12, APP-17 | Assistant on, with Ollama found on this computer. The Model list shows its models, and the choice is the default for every plugin. Check again, and the Ollama address marked Advanced. |
| `app-settings-ai-remote` | APP-17 | Ollama at another address. Where it runs says Another computer, and says what goes there. |
| `app-settings-tool` | APP-32 | Chunk 25. Advanced with two tool servers connected, one on another computer, and a field to add another. Each has its address, how many tools it has, Check again, and Remove. Other groups are left out, so the group shows. |
| `app-settings-tool-empty` | APP-32 | Advanced with nothing connected, and Connect. |
| `app-catalog-tools` | APP-33 | Chunk 25. An installed plugin, with "Tools it can use": each line says what it sends and which tool it uses, with Ask each time, Allow, or Off. |
| `app-settings-ai-none` | APP-12, APP-13, APP-17 | Assistant on, and no model found. Says Ollama is not answering at the address, with Check again. The Download row picks a size, and says the memory it needs and where the files come from. |
| `app-settings-ai-cloud-setup` | APP-14 | The local assistant as it was, and a Cloud service group with the address, model, API key, and Connect. Other groups are left out, so the two show. |
| `app-settings-ai-cloud` | APP-14 | Connected beside local. The local model is still in use, and the key is in the keychain, with Remove. |
| `app-settings-ai-cloud-default` | APP-14, APP-17 | The cloud model chosen as the default. Where it runs says In the cloud, and says what goes there. |
| `app-confirm-cloud` | APP-14 | Dialog over settings or the panel, the first time a model at an address is chosen. What is asked, and what a button adds, leaves this computer for that address. Stay on this computer is the main action. |
| `app-backup` | APP-21 | Dialog over settings. A passphrase entered twice, what the backup holds and leaves out, and that a lost passphrase cannot be recovered. Cancel, or Choose where to save. |
| `app-restore` | APP-21 | Dialog over settings, also opened from first run. The picked file, its passphrase, and what it replaces. Cancel, or Restore. On a fresh install the replace warning is left out. |
| `app-restore-done` | APP-21 | Dialog after the restart. The journey is back, and which accounts to reconnect. |
| `app-handover` | APP-37, GM-33, DR-05 | Dialog over Uplink's Accounts. The Uplink and Downlink icons with an arrow. Send services to Downlink: a copy of what is ticked, once, and neither plugin reads the other. Each service with its name and domains and a checkbox. One skipped in Uplink is unticked. A line names what is not sent and that nothing leaves the computer. Cancel and "Send 11 services". |
| `app-catalog-new-permission` | APP-05 | After an update, the plugin is off until the user decides. The new line, then Accept and turn on, or Keep it off. |
| `app-settings-update` | APP-20 | The Updates group with a version ready, what it changes, and Install. |
| `app-confirm-update` | APP-20 | Dialog over settings, with a job running. What pauses, the signature check, the restart, and a plugin that needs an answer. "Running now" lists the title of every running job, from any plugin, and the app names no plugin itself. With nothing running, that sentence is left out and the main button says Install. Not now, or Pause and install. |
| `app-move-folder` | APP-18 | Dialog over settings. From and to, then what happens: jobs pause, the app restarts, the old folder is deleted. Cancel, or Move. |
| `app-folder-missing` | APP-18 | Full screen, no shell. The folder the app expected is not there. Try again, or Use another folder. |
