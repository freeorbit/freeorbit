# Changelog

What changed in each release, written for the people who use the app. A release's notes are its section here. The steps are in [releasing.md](docs/workflow/releasing.md).

<!--
Notes template. `pnpm release:check` fails a release whose notes break it.

## X.Y.Z (YYYY-MM-DD)

A sentence or two on what this release is about, for the user.

### Before you update
- Only when needed: data that moves, a setting that resets, something that stops working.

### New
- What the user can now do. Start with **Uplink:** or another area when it helps.

### Changed
- What works differently now, and what to do about it.

### Fixed
- What used to go wrong, as the user saw it.

### Known issues
- What is still wrong, and a way around it.

Keep the headings in this order, and leave out one with no entries.
At least one entry goes under New, Changed, or Fixed.
No internal IDs, such as APP-35 or E2E-022, and no chunk names.
-->

## Unreleased

The first release of Freeorbit, a desktop app that puts you in control of your data, one plugin at a time. It comes with two plugins: Uplink moves your email away from Gmail, and Downlink asks companies what they hold about you. The assistant is optional throughout.

### Before you update
- If you installed the first pre-release, its data stays in the old Dealphabet folder, and this version starts fresh.

### New
- Install, turn off, and uninstall plugins from the catalog, with what each one will use shown first. Uninstalling can delete everything the plugin saved.
- Your progress is kept as you go, and the app offers to pick up where you left off.
- **Uplink:** Choose a new email provider, set up the new mailbox, and move your mail, contacts, and calendar from a Google Takeout archive or straight from Gmail.
- **Uplink:** Scan your mail for the services still tied to your Gmail address, sort them, and work through them as a checklist with a guide for each. Export the checklist to Markdown or CSV.
- **Uplink:** Set up forwarding and filters, tell your contacts your new address, then watch for stragglers before you retire the old account.
- **Uplink:** Send the services on your checklist to Downlink, after seeing every row that goes. Downlink adds each one once, matched to its company list where it can, and neither plugin reads the other's data.
- **Downlink:** Pick a company, choose your rights, and get a filled request letter to send by email, web form, or post.
- **Downlink:** Track each request's legal deadline, with reminders, complaints to the regulator, and an export of every request to CSV.
- **Downlink:** With the assistant on, ask whether a company's reply answers what you asked, ask about your rights on any step, and have your letter reworded. The reworded letter waits beside yours until you choose it, and Downlink warns you when it no longer names what you asked for or the deadline. None of this is legal advice, and nothing is ticked or marked for you.
- An optional assistant runs on this computer with Ollama or a model you download, or in the cloud if you opt in. It helps compare providers, explain a row, and draft notes and guides.
- Encrypted backup and restore, and moving the data folder, from Settings.
- Choose the look: light or dark, color scheme, density, font, text size, and corners. The window works down to 800 by 560.

### Known issues
- A Google Takeout made in a language other than English is read as having no mail.
- The Windows installer has not been tried on Windows yet.
