# Vision

An app and plugin ecosystem that puts people in control of their digital life, their data, and their information. Every plugin is built around that aim. AI is always optional, and the user's choice comes first.

## Problem

People's digital lives sit inside services they do not control, and taking that control back is hard, slow, and scattered.

Leaving Gmail shows the shape of it. It is a real project, and the tools cover only parts of it:

- One tool moves mail into one provider.
- Another lists the services tied to the address, then stops.
- The slow part, changing the email on each bank, shop, and subscription, is a spreadsheet.

People stall because no single place holds the whole journey and remembers where they left off.

The same shape shows up for other Google services, for other vendors, and for other parts of a digital life. Email is the first one because it is the account everything else hangs off. It is the first plugin, not the limit of the app.

## Goals

- One desktop app that hosts plugins for taking control of a digital life, including long, pausable journeys. Leaving Gmail is the first.
- A plugin for each job. The plugin brings its own screens and its own logic. The app supplies the shell: catalog, permissions, progress, storage, and an optional assistant.
- Every plugin leaves the user with more control of their data and information than they had before.
- A default path a non-technical person can finish, and advanced options, marked as such, for people who want IMAP, their own domain, or an export.
- Progress that survives quitting the app. A journey can take days or weeks, not one sitting.
- Data stays on the machine. The user can see what a plugin stores and can delete it.

## Non-goals

- Step 1 does not choose a tech stack, a UI toolkit, or a hosting model. Those are Step 3.
- The app does not become a replacement for the services it helps people leave. The Gmail plugin is not a mail client. It moves mail and then gets out of the way.
- The app does not choose for the user. The Gmail plugin helps them compare providers, then follows their choice.
- AI is not required to finish any plugin. Shipping a model inside the installer is not a goal. Downloading one later, if the user asks, is.
- Community plugins are not part of the first build. The shape should allow them. The first plugins are ones we ship.
- macOS is later. Linux and Windows come first.
- Automating logins on third-party sites to change an email address is not the default. The default is a guide. Whether automation is ever in scope is an open question on the Gmail plugin.

## Principles

- **The user is in control.** A plugin belongs in this app only if it gives people more control of their digital life, their data, or their information.
- **AI is always optional.** A plugin's journey works with AI off, with no model downloaded, and with no account at a cloud AI vendor.
- **User choice first.** Provider, AI on or off, local or cloud, the advanced options or not. The app recommends. The user decides.
- **Local first.** What a plugin saves, and any model, stay on the machine unless the user explicitly sends something (something a plugin sends, or a cloud model prompt).
- **Smallest honest step.** Show the size of the job up front, then one phase at a time. Do not pretend a hundred account updates will be one click.
- **Recoverable.** Pause, quit, reboot, resume. A failed step does not lose that plugin's progress.
- **Permission is visible.** A plugin declares what it needs (hosts, accounts, storage, optional AI actions). The user approves that at install time.

## Name

The app is named Freeorbit (2026-11-03). Nobody owns space. The app is a journey out of the pull of the services a digital life sits inside, on a course the user sets. Freeorbit is the working name until the rename. The plugin names and the rest of the branding are still to be decided, based on this vision.
