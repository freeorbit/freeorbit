# Crosslink user stories

Stories for the plugin journey in [overview.md](overview.md). App shell behavior (install, pause, resume, settings, step help, guides, hand-overs) is in [the app stories](../../app/user-stories.md).

Every story in the phases finishes with the AI assistant off and with no model downloaded. The last section is the optional assistant, which names the path that already exists without it.

The overview and every step explain themselves in step help (APP-23), which the user can hide one step at a time. Each step story says what its help covers. Every browser, manager, and authenticator guide is a guide document (APP-24) with its sources and the date they were checked.

A source is one place that holds sign-ins: a browser profile on this computer, a phone, or an authenticator app. A site is one address the sign-ins are for.

## Overview

### PW-01. See where my move stands

As an everyday user, I want one page that shows every source and what each is waiting on, so that I can come back after days and know what to do next.

Acceptance:

- The overview shows the four blocks (Prepare, Move, Clean up, Strengthen) and each block's state: Not started, In progress, or Done.
- It lists my sources, each with its kind, the name I gave it, and the phase it is in.
- It suggests one next step. An export file I brought in and have not deleted comes first, then Prepare, then the source furthest along in Move, then Clean up, then the most important site in Strengthen. The rest stays visible and I can open any source or site. Risk: high (privacy)
- Before I have ticked a source, it says what the plugin does and opens on Where your sign-ins are.
- Strengthen shows how many sites are still to do, and how many of them are on the important list or starred.
- The overview's help says the plugin never holds a password, never signs in anywhere for me, and that what it keeps stays on this machine.
- The step finishes with AI off.

## Prepare

### PW-02. Say where my sign-ins are

As an everyday user, I want to tick where my passwords and codes are saved, so that the plugin can plan a move for each.

Acceptance:

- I can tick browsers (Chrome, Edge, Brave, Vivaldi, Opera, Firefox, Safari, Apple Passwords), phones (Android, iPhone), and authenticator apps (Google Authenticator, Microsoft Authenticator, Authy). Each tick becomes a source.
- I can add the same browser more than once and name each, such as "Chrome, work profile", because each profile exports on its own.
- Safari and Apple Passwords are offered on every computer. On a computer that is not a Mac, their guides say to export and import on the Mac, so the file never moves between computers. Risk: high (privacy)
- A phone source says that most phones cannot export a file, and that its sign-ins move by syncing to a desktop browser that is a source, or by the manager's phone app.
- I can remove a source. What the plugin kept for it goes. A site it held stays in Strengthen when another source holds it, or when I starred it, did a task on it, or sent it to Downlink, and then says it came from a removed source. Usernames only that source held go with it. Risk: high (irreversible)
- I can add a source at any time, and the overview shows it.
- The step's help says the plugin will not look in my browsers to find them, and why.
- The step finishes with AI off.
- If I remove a source whose export I brought in and have not deleted, the plugin first names the file and its folder and offers to delete it. If I decline, the source is still removed, and the file stays where it is. Risk: high (privacy)

### PW-03. Choose a password manager

As an everyday user, I want to compare password managers in plain words, so that I pick one I trust.

Acceptance:

- Bitwarden, KeePassXC, and Proton Pass are shown side by side, in a fixed order that is not a ranking.
- Each shows its plans and price, where my passwords are kept (their cloud, or a file I keep), whether it is open source, where it runs, whether it syncs, whether it holds two-factor codes and on which plan, and whether it takes passkeys from another app.
- Each fact comes from shipped data with the date it was checked and a source link.
- I can pick "One I already use" and type its name. Its guides are general, and the plugin says so.
- I pick explicitly. The plugin does not pick for me, and nothing is preselected.
- I can change my pick later. Sources already imported keep their status, and the plugin says the import was into the earlier manager.
- The step's help says the plugin is not paid by any of them.
- The step finishes with AI off.

### PW-04. Set up the manager

As an everyday user, I want to be guided through setting up the manager, so that I do not lock myself out on day one.

Acceptance:

- A guide for my manager covers creating the account or file, choosing the main password, keeping its recovery details somewhere safe, and adding its browser extension to each browser I will keep.
- KeePassXC's guide says where the file is, and that backing it up is mine to do.
- The guide says the main password is the one I must not lose, and that the plugin does not keep it.
- I mark the step done. The plugin cannot check it.
- The step finishes with AI off.

## Move

### PW-05. Export a browser

As an everyday user, I want the export steps for this browser on this computer, so that I get the file without searching.

Acceptance:

- The guide is for the source's browser and this computer's system, and shows the address of the browser's own export page, with Copy, where the browser has one.
- Before the steps, it says the file holds every password in plain text, and to save it in a folder that is not synced or backed up, never to a cloud folder. Risk: high (privacy)
- For a phone source, the guide is to sync that phone to a desktop browser that is a source and export there, or to use the manager's phone app.
- I mark the source exported, with the date.
- The step's help says what the export leaves out: passkeys, payment cards, and addresses, and for Apple, Wi-Fi passwords and shared groups.
- The step finishes with AI off.

### PW-06. Bring the export in

As an everyday user, I want the plugin to read my export once, so that it can check the import and list my sites without keeping my passwords.

Acceptance:

- This step is optional. If I skip it, the check is a count I type (PW-08), and Strengthen has no sites from this source until I add them.
- I pick the file. The plugin reads only that file, once, while the step is open. It does not move, copy, or keep the file. Risk: high (privacy)
- It knows the export of each browser by its columns: the Chromium shape, Firefox's, and Apple's, and Safari's ZIP with its CSV inside. Any other file is refused, naming the three shapes, and nothing is kept. Risk: high (outside input)
- It keeps, per entry, the site's host, with no path or query, and the username. It never keeps a password, a note, a two-factor secret, or anything made from a password that could be checked against a guess. Risk: high (privacy)
- It works out which sites share exactly the same password, character for character, with another site among the files I bring in together, and keeps only that they share one, as a group number. Risk: high (privacy)
- It shows the count of entries, sites, and entries with no username, and says what it kept and what it did not.
- An Android app entry shows as its app name. A Firefox HTTP sign-in shows its site with "HTTP sign-in". An entry with no address is counted and named as such.
- A file over 32 MB (33,554,432 bytes), a Safari ZIP whose CSV unpacks past that, a broken row, or a quote that never closes is refused with the row number, and nothing is kept from that file. Risk: high (outside input)
- I can bring in several files at once, from different sources.
- The step finishes with AI off.
- When I bring in several files and one is refused, the others are read, shared passwords are found among them, and the step names the file left out. Risk: high (outside input)
- The plugin never opens a browser's own password store, or any file I did not pick. Risk: high (privacy)
- Reading the file leaves it exactly as it was, so my import reads what I exported. Risk: high (irreversible)
- When a file is refused, the step names it and its folder, and says to delete it if it holds passwords. Nothing of it is kept after. Risk: high (privacy)
- On a computer that is not a Mac, a Safari or Apple Passwords source's bring-in step says the file belongs on the Mac, and offers no file to pick. Risk: high (privacy)
- If the app stops during a bring-in, nothing from it is kept, and I bring the files in again. Risk: high (outside input)

### PW-07. Import into the manager

As an everyday user, I want the import steps for this file into my manager, so that it lands in one go.

Acceptance:

- The guide is for this source's export into the manager I chose. KeePassXC's says which column goes where.
- Apple's export brings its two-factor codes along into Bitwarden. The guide says so, and which managers leave them out.
- The guide says that importing the same file twice makes duplicates, and how to undo an import in my manager.
- I mark the source imported, with the date.
- The step finishes with AI off.

### PW-08. Check it landed

As an everyday user, I want to compare what left with what arrived, so that I know nothing was lost before I delete anything.

Acceptance:

- When I brought the export in, the plugin shows its count. Otherwise I type the count my browser showed.
- I type the count my manager shows after the import. The plugin says whether they match.
- When they differ, it lists the usual reasons: entries with no address, duplicates the manager merged, an import that ran twice, and a file from a different profile. I can still mark it checked, and the difference stays on the source. Risk: high (irreversible)
- When I brought in more than one source, it lists the sites and usernames found in more than one, so I can tidy duplicates in the manager.
- The step's help suggests opening three sites I use often from the manager to be sure.
- The step finishes with AI off.

### PW-09. Move passkeys

As an everyday user, I want to know which passkeys I have and how each can move, so that I do not lose a way to sign in.

Acceptance:

- For each source that can hold passkeys (Chrome and Google Password Manager, Apple Passwords, Edge, a manager I already use), a guide says how to see them.
- Where the source and my manager can pass passkeys app to app, on a phone or a Mac, the guide gives those steps.
- Otherwise the guide says to sign in to each site with the passkey, add a new passkey from my manager, and remove the old one. I can add each site to Strengthen from here.
- I mark passkeys moved, none, or left for later. Left for later blocks removing that source (PW-16) until I change it. Risk: high (irreversible)
- The step finishes with AI off.

### PW-10. Delete the export

As an everyday user, I want the export file gone once it has landed, so that no plain copy of my passwords is left behind.

Acceptance:

- Once a source is checked, its next step is deleting the export, and the overview puts it first (PW-01). Risk: high (privacy)
- When I brought the file in, I can delete it from here. The plugin names the file and its folder, asks once, and deletes it without the trash. It deletes nothing else. Risk: high (irreversible)
- When I did not bring it in, the guide says how to delete it and empty the trash, and I mark it deleted.
- The step says a delete is not a secure wipe on most drives, and that a sync folder or a backup may hold a copy, which I should delete there too. Risk: high (privacy)
- I mark the export deleted, with the date.
- The step finishes with AI off.
- If the file is no longer where I brought it in from, or is not the same file, because its size, its modified time, or the system's id for it changed, the plugin says so and deletes nothing. Risk: high (irreversible)

### PW-11. Choose where my codes go

As an everyday user, I want to choose where my two-factor codes live, so that they are not tied to one vendor.

Acceptance:

- I can pick a separate authenticator (Ente Auth, 2FAS, Aegis, Proton Authenticator) or my manager's own codes, when it holds them.
- The trade-off is in plain words: apart, losing one does not lose both; together, there is one app to keep.
- Each authenticator shows the phones and computers it runs on, whether it is open source, how it backs up, and which apps it can take codes from, from shipped data with its checked date.
- When my manager holds codes only on a paid plan, the choice says so.
- I can change my pick later. Codes already moved say where they went.
- The step finishes with AI off.

### PW-12. Move codes that can be exported

As an everyday user, I want to move my codes in a batch where the old app allows it, so that I do not visit every site.

Acceptance:

- For Google Authenticator, the guide is its transfer screen, which shows QR codes of a few accounts each, scanned by my new app. The plugin never reads a code or a QR.
- For Apple Passwords, the codes come with the passwords (PW-07), or by the app-to-app transfer on a Mac or iPhone.
- I type how many accounts the old app shows, and how many the new app shows after. The plugin says whether they match.
- I can mark each account that did not move, by its name, and it joins the site-by-site list (PW-13).
- I mark the source's codes moved, with the date. Risk: high (irreversible)
- The step finishes with AI off.

### PW-13. Move codes site by site

As an everyday user, I want a list of the sites whose codes cannot be exported, so that I can move them one at a time over days.

Acceptance:

- For Microsoft Authenticator and Authy, which cannot export, and for accounts that did not move (PW-12), I add each account by the name the old app shows. I can pick it from my sites when the name matches one.
- Each site's steps: sign in, add the new app as an authenticator, check a code from it, save new recovery codes somewhere safe, then remove the old app. The plugin does not keep the recovery codes.
- Each site has a status: To do, New app added, Old app removed. I can go back a status.
- A site on the shipped list links to its own two-factor settings page.
- The list shows how many are left.
- The step finishes with AI off.

## Clean up

### PW-14. See what stays behind

As an everyday user, I want to know what a browser still holds before I clear it, so that I do not delete something I meant to keep.

Acceptance:

- Before a source's remove step, the plugin lists what the export did not carry: passkeys (with PW-09's status), payment cards, addresses, and, for Apple, Wi-Fi passwords and shared groups.
- For each, the guide says where to see it in that browser. I mark each moved, not needed, or kept in the browser.
- The step finishes with AI off.

### PW-15. Find sites I sign in to with another account

As an everyday user, I want to find the sites I sign in to with Google, Apple, or Facebook, so that they do not break when I leave that account.

Acceptance:

- A guide opens each provider's list of connected sites in my web browser.
- I add each site by name. It joins Strengthen, marked as signing in with that provider, with the task to give it a password of its own in my manager.
- The step's help says these sites are not in any export.
- The step finishes with AI off.

### PW-16. Remove passwords from a browser

As an everyday user, I want my passwords gone from the browser and its cloud, so that only my manager holds them.

Acceptance:

- The step opens only once the source is checked, its export deleted, and its passkeys not left for later. It says which of these is missing. Risk: high (irreversible)
- The guide is the browser's own delete for everything it saved, on this computer and in its account's sync, and then turning off its offer to save passwords.
- Chrome's guide warns against deleting browsing data for this, because with sync on it clears every synced device without the checks above. Risk: high (irreversible)
- Apple's guide says deleted items wait 30 days in Deleted, and to empty it. Edge's says it has no delete-all, and how to reset its sync data.
- The guide says other devices signed in to the same browser account lose the passwords too, and to install the manager there first. Risk: high (irreversible)
- I mark the source removed, with the date.
- The step finishes with AI off.
- For Apple Passwords, removing also waits until its two-factor codes are marked moved. Risk: high (irreversible)

### PW-17. End the old authenticator's cloud

As an everyday user, I want my codes gone from the old vendor's cloud, so that my move really ends there.

Acceptance:

- The step opens once an authenticator source's codes are moved and every site on its site-by-site list is at New app added or later. It says how many are left otherwise. Risk: high (irreversible)
- Google Authenticator's guide turns off its sync to the Google account and removes the copy there. Microsoft Authenticator's turns off its backup. Authy's deletes its tokens, turns off backups and other devices, and deletes the account, in that order. Risk: high (irreversible)
- Each guide says to keep the old app until every site's new code has worked once. Risk: high (irreversible)
- I mark the source ended, with the date.
- The step finishes with AI off.
- When the account counts I typed for the old and new app differ, the step says so and asks me to confirm before it opens. Risk: high (irreversible)

## Strengthen

### PW-18. See my sites, most important first

As an everyday user, I want my sites in the order they matter, so that I spend my effort where it counts.

Acceptance:

- The list holds each site from the exports I brought in (PW-06), from authenticators (PW-13), and those I added (PW-15, PW-22), once each by host, with its usernames and sources.
- Sites on the shipped important list come first, grouped by kind (email, money, government, health, shopping, social), then sites I starred, then the rest by name. I can star or unstar any site.
- Each site shows its tasks and their status: change a reused password, turn on two-factor, add a passkey, close the account.
- I can mark a site done, or skip it. Skipped sites stay at the end, and I can unskip them.
- I can search the list by host or username.
- The step's help says the list never held a password, and that the manager's own report finds weak and breached passwords.
- The step finishes with AI off.

### PW-19. Change a reused password

As an everyday user, I want to see which sites share a password, so that I change the ones that matter.

Acceptance:

- A site that shared a password with another site (PW-06) has the task, with the names of the other sites in its group.
- The plugin never shows or knows the password. The guide says to open the site, change the password with the manager's generator, and save it in the manager.
- I mark it changed. When every site in a group but one is changed, the last one's task is done too.
- The step finishes with AI off.

### PW-20. Turn on two-factor or a passkey

As an everyday user, I want to know what each site supports and where to turn it on, so that I do not search each one.

Acceptance:

- A site on the shipped list shows whether it supports two-factor codes, passkeys, both, or neither, with a link to its settings page and the date it was checked.
- A site not on the list says the plugin does not know, and offers its general guide.
- The task's steps send codes to the authenticator I chose (PW-11) and passkeys to my manager, and say to save the recovery codes.
- I mark the task done or not offered by the site.
- The step finishes with AI off.

### PW-21. Close an account or ask what it held

As an everyday user, I want to close accounts I no longer use, and ask what they kept, so that fewer places hold my details.

Acceptance:

- A site can have the task Close the account, with a guide where the shipped list has one, and a link to the site otherwise.
- When Downlink is installed and on, I can send sites to it to ask what they hold or to erase it, through the app's hand-over (APP-37). Each goes with its name and host only, never a username. Risk: high (privacy)
- The guide says to delete the entry from my manager only after the account is closed.
- I mark the account closed.
- The step finishes with AI off.

### PW-22. Add a site by hand

As an everyday user, I want to add a site the exports did not hold, so that my list is whole.

Acceptance:

- I can add a site by its address or name. It is marked as added by me.
- A site already on the list, by the same host, ignoring case, `www.`, and the default port, is not added twice.
- The step finishes with AI off.

### PW-23. Bring in a newer export

As an everyday user, I want to bring in a fresh export later, so that sites a browser saved since are on my list.

Acceptance:

- I can bring in an export for a source at any time (PW-06). New sites join the list. Sites already there keep their stars and statuses.
- Which sites share a password is worked out again among the files I bring in together, and replaces only the groups found among those sources. A group that reached another source stays until I mark it or bring both in again. A changed task stays done.
- The new file gets its own delete step (PW-10).
- The step finishes with AI off.

## Optional assistant

### PW-24. Ask about the step on screen

As an everyday user with AI on, I want to ask about the step I am on, so that I understand it in my own words.

Acceptance:

- With AI on, the assistant can answer questions about the step on screen, its help, and its guide.
- It is sent the step's name, its help, and its guide's text, and nothing else: never an export, a site, a username, a count, or a status. Risk: high (privacy)
- With AI off, the step help and the guide are the same answers in writing. Turning AI off returns me to them.
- What the assistant is sent never holds a name I gave a source, a file name or folder, or a site, even when the step on screen shows them. Risk: high (privacy)
