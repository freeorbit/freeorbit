# App screens

Frames in the `App` section of [docs/design/Dealphabet.free](../../design/Dealphabet.free), drawn to the [design direction](../../design/direction.md). Each one is 1280 by 800, with the shell sidebar on the left. AI is off in every frame except `app-settings-ai-download` and `app-confirm-cloud`, which are the opt-in path. See [the Lunacy project](../../design/lunacy.md). PNG and SVG copies are in [docs/design/review/app](../../design/review/app).

The open plugin (APP-10) and the assistant panel (APP-15, APP-16) are drawn in the plugin's section, as `gm-overview` and the `-ai` frames. The app does not have a separate workspace frame.

| Frame | Stories | What it shows |
| --- | --- | --- |
| `app-privacy` | APP-01, APP-02 | First run, one full screen, no shell. Four promises, then "Continue to the catalog". The same promise opens again from Settings. No model prompt. |
| `app-catalog-install` | APP-03, APP-04 | Catalog with nothing installed. Plugin list on the left. The selected plugin on the right shows what it will use (hosts, accounts, storage, optional AI), with Install and Not now. |
| `app-catalog` | APP-05, APP-09, APP-11 | Catalog with the plugin installed. "Your move" card with Open as the main action, a "Version 1.3 is ready" card with Update and Later, what it uses, Turn off, and Uninstall in the danger color. |
| `app-catalog-off` | APP-06 | Plugin turned off. "Your data is kept" with Turn on, what still happens while off, then Delete data and Uninstall. |
| `app-confirm-uninstall` | APP-07 | Dialog over the catalog. Keep my data (default) or Delete my data too. Cancel, or Uninstall. |
| `app-confirm-delete-data` | APP-08 | Dialog over the catalog. What is deleted from this computer and what is not. The plugin supplies the lines. This frame shows De-Google Gmail's: the checklist, mail headers, Gmail itself, the new provider, and backup files. Cancel, or Delete data. |
| `app-settings` | APP-12, APP-17, APP-18, APP-19, APP-20, APP-21, APP-22 | One page, two columns. Privacy, storage and backup, and app update on the left. Appearance, Assistant (off), and advanced mode on the right. Appearance has a Light and Dark switch with Dark selected, and four accent swatches (Sage, Blue, Violet, Amber) with Sage selected and named. The frame stays dark. Light is not drawn as a second frame. |
| `app-settings-ai-download` | APP-13 | Assistant turned on, This computer selected, model download at 42% with Cancel. The shell Activity box shows the download. |
| `app-confirm-cloud` | APP-14 | Dialog over settings. A cloud model sends text off this computer. Stay on this computer is the main action. |
