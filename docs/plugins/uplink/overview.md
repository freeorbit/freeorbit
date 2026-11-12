# Uplink

Move your email, for Gmail™. The first plugin. It takes one Gmail address through the whole move to a new provider. It is a built-in plugin: its screens and its logic ship with the app.

Gmail is a trademark of Google LLC, so the plugin names it only after "for", as Google's branding guidance allows. Story prefix: `GM-`. Stories are in [user-stories.md](user-stories.md). Flows are in [user-flows.md](user-flows.md).

## Purpose

The user can finish leaving Gmail without assembling Vanish, a spreadsheet, an importer, and a desktop mail client themselves. The plugin remembers the checklist and the phase. The user does the part only they can do: signing up, and changing the address on each service.

## Who it is for

The everyday user described in [personas](../../app/personas.md), with options marked Advanced for the power user. The journey is completable with the AI assistant off and with no model downloaded.

## Phases

```mermaid
flowchart LR
  assess[Assess Gmail] --> choose[Choose provider]
  choose --> setup[Set up new account]
  setup --> move[Move mail contacts calendar]
  move --> forward[Forwarding and filters]
  forward --> discover[Discover and categorize accounts]
  discover --> update[Guided account updates]
  update --> notify[Notify contacts]
  notify --> monitor[Monitor stragglers]
  monitor --> retire[Retire Gmail]
```

The user can pause between any two phases, and inside a phase. They can go back to fix a choice (a different provider, a folder they skipped) without losing the checklist.

| Phase | What the user gets |
| --- | --- |
| Assess | A read-only Takeout archive and a plain summary.<br>• Mailbox size, contacts, and calendars<br>• An estimate of how many services use the address<br>• It says the archive is a snapshot |
| Choose provider | A list of what each provider offers, and an explicit pick. The list stands on its own. A provider added later is another row. |
| Set up | A guided creation of the new account at the provider they picked. The plugin does not create the account for them. |
| Move | Mail, contacts, and calendar copied across, then a check that the copy landed. |
| Forwarding and filters | New mail forwarded, with the option to keep a copy in Gmail. A look at filters and labels worth recreating. |
| Discover | A header scan that groups mail by organization.<br>• A catalog hit names the service and sets its category<br>• Otherwise one clear kind may suggest a category, or it stays Unsorted<br>• A service added by name starts Unsorted |
| Guided updates | One service at a time: guide sections or the user's pasted note, the domains and addresses seen in the archive, and a status. |
| Notify | A chosen set of contacts, an editable message, sent from the new address. |
| Monitor | Mail that arrives after the Takeout export can add a service to the checklist. The plugin watches the new mailbox, because the archive cannot show that mail. |
| Retire | A final Takeout backup, then either leave Gmail dormant or delete it, with a warning about the rest of the Google account. |

The advanced options are own domain and IMAP with an app password. They are always shown, each with an Advanced tag. Checklist export is shown for everyone, untagged. They are extra doors into the same phases, not a second journey. The Takeout archive is the everyday path, not an advanced door.

The plugin's overview groups these phases into four blocks:

| Block | Phases inside it |
| --- | --- |
| Prepare | Assess, choose provider, set up the new account |
| Move | Mail, contacts, calendar, forwarding, filters |
| Accounts | Discover, guided updates, notify contacts |
| Finish | Monitor stragglers, Takeout backup, retire Gmail |

The blocks run in any order. A block that needs another says so, and the rest stay open, so Accounts can be in progress while Move still waits on an import (added 2026-11-09).

## In scope

- One Gmail mailbox per journey. A second address is a second run, not a batch.
- Mail, contacts, and calendar.
- Forwarding during the transition.
- Finding services and guiding the email change, the unsubscribe, or the account deletion.
- Notifying contacts the user picks.
- Watching for stragglers, then a deliberate retire step.

## Out of scope for this plugin

Held back so Step 1 stays about the mailbox. Several of these are future plugins, listed in [ideas](../../app/ideas.md).

- Google Drive, Photos, YouTube, Chrome passwords, and Android. Calendar and contacts move here only as part of the mailbox migration.
- Acting as a day-to-day mail client after the move.
- Changing passwords, enabling two-factor, or auditing security on the services it finds.
- Logging into third-party sites and changing the email for the user. The default is a guide. Whether automation is ever in scope is settled as no for now, in the [resolved questions](../../log/questions-resolved.md).
- Picking the provider for the user, or taking payment for a provider.
- Hosting the new mailbox.

## AI

Optional, and off unless the user has turned it on in app settings. Each AI help has a written path that works with AI off:

| With AI on | With AI off |
| --- | --- |
| Answer a question about the providers on screen | The list of offerings |
| Explain why a sender was flagged | The category and the kinds shown on the row |
| Propose a guide the user can save | The shipped guide, or the user's own |
| Find or check guides for many services in one run, with Claude (Guides tab) | The shipped guide, the user's own, or Find a guide one at a time |
| Draft the notification | The editable template |

## Backlog, not this pass

- More than one mailbox in one journey.
- A shared family checklist.
- Importing filters automatically instead of listing them for the user to recreate.
- Writing the per-service instructions as a community catalog. Captured as an open question, not built in Step 1.
