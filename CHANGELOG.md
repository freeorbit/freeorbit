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

## 0.3.1 (2026-12-13)

Freeorbit now comes for Macs with Apple silicon.

### New
- A Mac download: a disk image for macOS 14 Sonoma and later, on Apple silicon. Open it and drag Freeorbit to Applications. Later updates arrive in the app, as on Linux and Windows.

### Known issues
- The Mac app is not notarized by Apple. The first time you open it, macOS says it cannot check the app: open System Settings, then Privacy & Security, and choose Open Anyway.
- The Mac app has not yet been tried on a real Mac. If something goes wrong, please open an issue on GitHub.

## 0.3.0 (2026-12-13)

Downlink's letters and due dates now follow the law more closely, Uplink's Guides tab counts the services that matter most, and Settings shows an update's notes clearly.

### New
- **Downlink:** Under the GDPR, sending proof of who you are pauses the deadline, and the days left resume when the proof arrives. Under the UK GDPR, a new month starts from its arrival. The proof box shows the new date before you send.
- Settings › Updates shows an update's notes with headings and lists, and scrolls when they are long.

### Changed
- **Uplink:** The Guides tab and the progress line count your key services (finance, government, health, work, social and subscriptions), such as "Guides for 9 of your 12 key services".
- **Uplink:** Find new lists key services first, already ticked, and folds the rest under Other services. Tick all ticks key services only.
- **Uplink:** A shopping or newsletter row that has an unsubscribe link no longer shows a gap mark.
- **Downlink:** Access and erasure letters ask for everything the law allows, and name the rule and any extension.
- **Downlink:** A letter saved for post takes its due date from when it is likely to arrive, and keeps that date when you mark it sent later.
- **Downlink:** The reply to a request for ID is worded to fit how the request went. In the UK, the reminder is a complaint to the company under section 164A, with a 30-day wait before you complain to the regulator.
- **Downlink:** The complaint step says when a regulator takes complaints only in its own language.
- **Downlink:** Letters save only as text files.

### Fixed
- **Downlink:** A deadline shows as passed only once it has.
- **Downlink:** Corrected addresses and complaint pages for regulators.
- **Downlink:** The note on what Downlink stores now says correctly what is sent.
- The install dialog no longer says nothing is running when it can't read the job list.

### Known issues
- **Uplink:** Mail from a friend on orange.fr or free.fr can add an Orange or Free row to your checklist. If you have no account there, leave the row alone.
- A Google Takeout made in a language other than English is read as having no mail.
- Windows warns that the setup comes from an unknown publisher, because it isn't code-signed. Choose More info, then Run anyway.

## 0.2.0 (2026-12-06)

Freeorbit has a new look, Nebula: a calm night sky with an amber accent and glass panels, and a pale light version, Daylight. A new Solid panels setting turns the sky and glass off.

### New
- Solid panels, in Settings under Appearance, turns the look's sky and glass off. The page becomes one plain colour, and panels, the sidebar, the page head, and the status bar become solid. Nothing on a screen moves.

### Changed
- The Freeorbit look is now Nebula: a blue-black night sky with an amber accent, sea-green for progress, and glass panels. In light, it is Daylight, a cool pale page with white panels. Every button and list is where it was.
- A new install starts with the amber accent in every look. An accent you already chose is kept.
- **Uplink:** The GMX and WEB.DE guides are gone, because a scan cannot find those accounts.

### Fixed
- **Uplink:** Mail from a friend's web.de address no longer adds a WEB.DE row to your checklist.
- **Uplink:** A paused copy names its folders again, and Tell your contacts' list and message fill their column.
- **Downlink:** When you mark a reply, the form scrolls clear of the buttons at the bottom.
- Settings keeps its page header in place, so nothing scrolls under the window buttons.
- In a narrow window, the catalog's list shows whole.

### Known issues
- **Downlink:** Access and erasure letters ask for less than the law allows, and a due date does not yet wait while a company checks your ID, or count from when a posted letter arrives. These come in the next release.
- **Uplink:** Mail from a friend on orange.fr or free.fr can add an Orange or Free row to your checklist. If you have no account there, leave the row alone.
- A Google Takeout made in a language other than English is read as having no mail.
- Windows warns that the setup comes from an unknown publisher, because it is not code-signed yet. Choose More info, then Run anyway.

## 0.1.0 (2026-12-03)

The first release of Freeorbit, a desktop app that puts you in control of your data, one plugin at a time. It comes with two plugins: Uplink moves your email away from Gmail, and Downlink asks companies what they hold about you. The assistant is optional throughout.

### Before you update
- If you installed the first pre-release, its data stays in the old Dealphabet folder, and this version starts fresh.
- This version cannot open the data of an earlier pre-release. Move or delete your data folder before you start it, and set up again.

### New
- Install, turn off, and uninstall plugins from the catalog, with what each one will use shown first. Uninstalling can delete everything the plugin saved.
- Your progress is kept as you go, and the app offers to pick up where you left off, even in a plugin you turned off. In Settings, choose whether opening the app asks, resumes a paused move, or goes to the catalog.
- Freeorbit updates itself: check from Settings, or allow a check each time it opens. An update installs only when its signature is Freeorbit's.
- **Uplink:** Choose a new email provider, set up the new mailbox, and move your mail, contacts, and calendar from a Google Takeout archive or straight from Gmail.
- **Uplink:** Choose each Takeout file in a list, see what each one holds, add more later, and read a part you left out. Until the scan, you can replace your mail with another export.
- **Uplink:** Scan your mail for the services still tied to your Gmail address, sort them, and work through them as a checklist with a guide for each. Export the checklist to Markdown or CSV.
- **Uplink:** Within each category, services are ordered by how much they matter, with the reasons shown, and each row says where its category came from. A company that mails you from two domains shows as one row, and Split keeps them apart.
- **Uplink:** Search the checklist by name or domain.
- **Uplink:** Step-by-step guides for about 90 services, including banks, phone companies, and government accounts in the US, UK, Australia, Canada, Germany, and France, each from the service's own help pages.
- **Uplink:** With Claude connected, Suggest categories sorts the services you have not placed. Only each service's name and domains are sent, and each suggestion stays marked as the assistant's until you confirm or move it.
- **Uplink:** With Claude connected, the Guides tab finds guides for many services in one run. You see what is sent, the estimated cost, and where it stops before it starts, then review, check, edit, or discard each guide found. It can also look for the tasks you added yourself and for Delete account.
- **Uplink:** Check existing guides that are over a year old for newer steps, and flag a guide as wrong, with an optional reason.
- **Uplink:** Set up forwarding and filters, tell your contacts your new address, then watch for stragglers before you retire the old account.
- **Uplink:** Send the services on your checklist to Downlink, after seeing every row that goes. Downlink adds each one once, matched to its company list where it can, and neither plugin reads the other's data.
- **Downlink:** Pick a company, choose your rights, and get a filled request letter to send by email, web form, or post.
- **Downlink:** Track each request's legal deadline, with reminders, complaints to the regulator, and an export of every request to CSV.
- **Downlink:** When you move country, unsent requests follow: an untouched letter is redrafted under the new law, and an edited one keeps your text with a note. A request you make by hand gets a plain letter and reminder.
- **Downlink:** With the assistant on, ask whether a company's reply answers what you asked, ask about your rights on any step, and have your letter reworded. Your name, account, and reference go to the assistant as placeholders and come back filled in. The reworded letter waits beside yours until you choose it, and Downlink warns you when it no longer names what you asked for, the deadline, or one of your details. None of this is legal advice, and nothing is ticked or marked for you.
- An optional assistant runs on this computer with Ollama or a model you download, or in the cloud if you opt in. It helps compare providers, explain a row, and draft notes and guides.
- Connect Claude in Settings with your own key, kept in the system keychain. Its spend is shown by month, each run has a cap you set, and Claude can also be the assistant's chat model.
- Encrypted backup and restore, and moving the data folder, from Settings. After a restore, the app lists each plugin to sign in to again.
- Choose the look: light or dark, color scheme, density, font, text size, and corners. The window works down to 800 by 560, and side-by-side panels can be widened by dragging their edge.

### Changed
- **Uplink:** Delete account warns you while forwarding is still on or the move is not checked, and names any sign-in that is not Gmail's.
- **Uplink:** On the Guides tab, Find new picks Change email and Other emails for each ticked service, with Delete account off until you tick it. Review shows one row a service, with a tab for each task.
- **Uplink:** When Claude finds no way to change your email on a service, that answer is kept, and the service leaves Find new.
- **Uplink:** Reading and copying a large Gmail mailbox is much faster, pauses between messages, and resumes where it stopped. The mailbox watch reads only new mail.
- **Uplink:** Long lists, such as the checklist, Guides, and your contacts in Tell, stay quick with thousands of rows.
- **Uplink:** Move's folders have Select all and Deselect all, and the status bar shows how many messages a job has done.
- A model download that fails its check is deleted, with Try again. The app warns when memory or disk looks short, and never blocks.
- Guide buttons and sources open only web and email links; anything else shows as text.

### Fixed
- **Uplink:** Every Guides run failed with "The compiled grammar is too large".
- **Uplink:** Folders with symbols in their names, such as a check mark, copy to the new mailbox.
- **Uplink:** A message the new mailbox turned away is tried again on Retry, and two messages that share an ID both copy.
- **Uplink:** A folder found after you signed in is no longer passed over in the copy.
- **Uplink:** A Takeout archive you moved or deleted is named, with Choose it again and Forget this archive, instead of an error.
- **Uplink:** Retry in Tell your contacts sends to everyone not yet sent, and a refused send says why. Accounts says when the scan could not be read, instead of Nothing to scan yet.
- **Uplink:** Mail dates are read in your time zone, mail you sent to yourself no longer makes a row, and an app password pasted with spaces works.
- A tool server whose search comes with a suggestions tool is now used for search, and when no search tool is picked the assistant says so, instead of that search is off.
- A data-folder move that was cut off is cleaned up at the next launch.

### Known issues
- A Google Takeout made in a language other than English is read as having no mail.
- Windows warns that the setup comes from an unknown publisher, because it is not code-signed yet. Choose More info, then Run anyway.
