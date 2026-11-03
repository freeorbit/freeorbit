# Ideas

Expanded from the starting notes. These are product ideas for Step 1. Where an idea needs a technical choice, it is listed under "Open questions" in the [build order](../log/build-order.md#open-questions) instead of being settled here.

## Plugin model

Everything the user does inside a migration lives in a plugin. De-Google Gmail is the first plugin, not the whole app.

A plugin includes both:

- **UI.** The screens for that journey, rendered inside the app shell.
- **Backend logic.** The work that talks to Gmail, a new provider, the filesystem, or a checklist store. The app does not hard-code Gmail.

A plugin declares what it needs, and the user approves it at install:

- Network hosts it will contact.
- Accounts it wants to connect (Gmail, the new mailbox).
- Storage it will keep on disk (the checklist, progress, cached headers).
- Optional AI actions it can offer. These are inert when AI is off. The plugin still installs and still runs.

Built-in plugins are developed with the app. Community plugins come later. Trust, signing, and review for those are open questions, not a design we are committing to now.

The app shell owns what every plugin needs in common: the catalog, install and remove, the permission prompt, a workspace that can pause and resume, settings, and the optional assistant panel.

## Later plugins

Context only. None of these are in scope until the Gmail plugin has its own Step 1 through Step 4 far enough to teach us the plugin shape.

- Google Drive
- Google Photos
- Google Calendar and Contacts as their own move, separate from the mailbox
- YouTube subscriptions and sign-in
- Android device accounts
- Data requests: ask companies what they hold, or to delete it, and track the deadlines. The next plugin (2026-11-03).
- Data broker opt-outs
- Chrome and Google Password Manager passwords into another manager

The comparison behind that order is in [next-plugin research](../research/next-plugin.md).

## AI assistant, optional

The assistant is off by default. First run does not ask the user to pick a model. A plugin never refuses to run because AI is off.

When the user turns it on, from settings, later:

- **Local is the default.** The app can download a recommended local model and show size and progress, so the user does not install a separate runner first. Using an existing local runner (for example one already on the machine) and bringing your own model are open questions.
- **Cloud is a further opt-in.** A second choice, not the default.
- **Per plugin.** Each built-in plugin may give the assistant a context and a set of tools tailored to that journey (explain a provider tradeoff, explain why a sender was flagged, draft the "I've moved" note). Those tools only add to screens that already work.
- **Closable.** Closing the panel does not change the plugin's behavior. Turning AI off mid-journey leaves the checklist, the move, and the drafts the user already edited where they are.

"No AI" is a supported configuration for the life of the app, not a temporary gap.

## Privacy

- Migration data stays on the machine.
- No telemetry by default. If a crash report or a usage ping is ever offered, it is opt-in, and it is an open question whether we offer it at all.
- The user can see what a plugin has stored and can delete that data without uninstalling the app.
- Connecting Gmail is read-only until a step truly needs a write (forwarding is the obvious write). The permission prompt says which.

## Platforms

Linux and Windows first. macOS when the app shell is real enough that a third build is a port rather than a redesign.

## Open source

The repo stays private until the project is mature enough to publish. The intention is to open source it. The license is an open question. Community plugins depend on that decision and come after it.

## What this idea set is not

It is not a promise that the app will automate logging into banks. It is not a promise that every provider's importer will be wrapped. It is not a mail client. The Gmail plugin's scope and the items explicitly left out are in [the plugin overview](../plugins/degoogle-gmail/overview.md).
