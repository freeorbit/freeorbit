# Vision

## Problem

Leaving Gmail is a real project, and it is scattered. One tool moves mail into one provider. Another lists the services tied to the address and then stops. The slow part, changing the email on each bank, shop, and subscription, is a spreadsheet. People stall because there is no single place that holds the whole journey and remembers where they left off.

The same shape will show up for other Google services, and for other vendors later. Email is the first one because it is the account everything else hangs off.

## Goals

- One desktop app that can host a long, pausable migration, starting with leaving Gmail.
- A plugin for each migration. The plugin brings its own screens and its own logic. The app supplies the shell: catalog, permissions, progress, storage, and an optional assistant.
- A default path a non-technical person can finish, and advanced options, marked as such, for people who want IMAP, their own domain, or an export.
- Progress that survives quitting the app. A migration takes days or weeks, not one sitting.
- Data stays on the machine. The user can see what a plugin stores and can delete it.

## Non-goals

- Step 1 does not choose a tech stack, a UI toolkit, or a hosting model. Those are Step 3.
- The app does not become a mail client. It moves mail and then gets out of the way.
- The app does not pick the new provider for the user. It helps them compare and then follows their choice.
- AI is not required to finish any plugin. Shipping a model inside the installer is not a goal. Downloading one later, if the user asks, is.
- Community plugins are not part of the first build. The shape should allow them. The first plugins are ones we ship.
- macOS is later. Linux and Windows come first.
- Automating logins on third-party sites to change an email address is not the default. The default is a guide. Whether automation is ever in scope is an open question on the Gmail plugin.

## Principles

- **Plugins are complete.** A plugin's journey works with AI off, with no model downloaded, and with no account at a cloud AI vendor.
- **User choice first.** Provider, AI on or off, local or cloud, the advanced options or not. The app recommends. The user decides.
- **Local first.** What a plugin saves, and any model, stay on the machine unless the user explicitly sends something (something a plugin sends, or a cloud model prompt).
- **Smallest honest step.** Show the size of the job up front, then one phase at a time. Do not pretend a hundred account updates will be one click.
- **Recoverable.** Pause, quit, reboot, resume. A failed step does not lose that plugin's progress.
- **Permission is visible.** A plugin declares what it needs (hosts, accounts, storage, optional AI tools). The user approves that at install time.
