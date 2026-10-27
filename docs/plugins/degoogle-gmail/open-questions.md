# De-Google Gmail open questions

Unresolved. The default in each case is what the stories already assume. A change goes in [decisions.md](../../decisions.md) before the stories are rewritten.

## Overview grouping (Step 2)

[design/direction.md](../../design/direction.md) assumes the overview groups the ten phases into four blocks: Prepare, Move, Accounts, and Finish. Whether that grouping holds, and whether Accounts deserves more than one block, is open until the overview is drawn and reviewed.

## How the plugin reaches Gmail

Three routes are known. Step 3 has to pick which ones the first build actually supports.

- **Gmail API.** Restricted scopes that read mail need a Google security assessment. That is slow and may rule this out for an early private build.
- **IMAP with an app password.** Works for accounts that still allow it. It is a power-user path in GM-26. It may be too brittle to be the only everyday path.
- **Takeout mbox import.** The user downloads the archive. The plugin never holds a Google credential. Discovery and "new mail still arriving" are weaker, because the file is a snapshot.

The everyday connect (GM-01) does not name a route yet on purpose.

## How the plugin writes to the new provider

Some providers do not offer a normal IMAP inbox for the copy.

- Proton and Tuta in particular may need a bridge, an export format, or their own import tool, with the plugin only guiding the user.
- Step 3 should say, per provider in the comparison, whether we copy mail ourselves, hand the user to the provider's importer, or both.
- Contacts and calendar have the same split: vCard and iCal files the user imports, versus CardDAV and CalDAV the plugin writes. Which one is the default is open.

## Where the per-service instructions come from

GM-16 needs a link and short instructions. We do not have a catalog yet.

- A small list we maintain for the most common services is the likely start.
- A community catalog, with some review before a link is shown, is a later idea. It depends on the project being open source and on a trust decision that is not made.
- What we show when a service is unknown is already specified: an honest gap, and the row can still be marked. That part is not an open question.

## Does the plugin ever change the email for the user?

The default is no. The user opens the service and follows the instructions. The plugin records the status.

Automating the change would mean storing credentials or driving a browser on banks and shops. That is a different product, with a different risk. Leave it out unless a later decision says otherwise. If it is ever in scope, it stays opt-in per service and never becomes the path GM-16 requires.

## Smaller questions for Step 3

- How "estimate of linked services" in GM-02 is counted before the full scan in GM-13, and how wrong it is allowed to be.
- How long the monitor phase keeps watching, and whether watching is a scheduled check or only while the app is open.
- What "delete the mailbox" in GM-23 is allowed to call. Guiding the user through Google's own delete page is the conservative option. Calling a delete API is not assumed.
