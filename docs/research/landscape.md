# Landscape: leaving Gmail

Summary of what already exists, and the gap Dealphabet is aimed at. Drawn from the raw chat in [deepseek-degoogle-gmail-migration.md](deepseek-degoogle-gmail-migration.md) (exported 2026-10-27). Treat provider limits and tool behavior as a snapshot. Recheck them before they become product copy.

## The job people actually have

Leaving Gmail is several jobs in a row:

1. Pick a new provider.
2. Move existing mail, contacts, and calendar.
3. Forward new mail so nothing is missed while accounts are updated.
4. Find every service tied to the old address.
5. Change the email on each service, or delete the account, or unsubscribe.
6. Tell important contacts.
7. Watch for mail that still arrives, then retire the old account.

People can do each piece with a different tool. Nobody offers the whole sequence as one desktop app that works with more than one destination.

## Tools that cover part of the job

| Tool | What it does | What it leaves out |
| --- | --- | --- |
| Murena /e/OS Gmail Migration Assistant | Imports mail, contacts, calendars, and Drive into Murena Workspace. Can set forwarding. Can scan inbox history for banks, subscriptions, and services and walk the user through updates. | Tied to /e/OS and Murena Workspace. Not a standalone app for an arbitrary new provider. |
| Proton Mail Easy Switch | Imports Gmail mail, contacts, and calendars after the user authorizes Google access. | One destination. Does not guide account-by-account email changes. |
| Provider importers (Zoho and others) | Pull existing mail into that provider. | Same limit: one destination, no guided update of other accounts. |
| Smart IMAP Server Migration Tool | Commercial bulk move of mail between IMAP accounts. | Mail only. No discovery, no guided updates. |
| A desktop client (Thunderbird, Outlook) | Both accounts added, then folders dragged across. Full control, fully manual. | No checklist, no categorization, no guidance. |
| Vanish (Chrome extension) | Scans Gmail for signups, welcome mail, and receipts. Builds a dashboard of services. | The list stops there. No step-by-step change of the email on each service. |
| GhostSweep | Paid inbox scan that inventories accounts and services. | Discovery, not a guided migration. |
| Paperweight | Open source, local-first inbox inventory. | Aimed at finding accounts to delete, not at changing the email and finishing a move. |
| find my accounts | User exports the inbox; the scan runs on the file, locally. | Same deletion focus. Privacy-friendly, not a migration guide. |

A common workaround is a scanner plus a spreadsheet or a task app, worked through by hand, sometimes with a password manager as a second list of logins. That is the process Dealphabet is meant to replace with one journey.

## Providers people are pointed at

"Best" depends on privacy, price, custom domain, and encryption. Figures below were rechecked against each provider's own pages on 2026-10-28. The comparison in the app uses the shorter lines in `plugins/degoogle-gmail/data/providers.toml`.

| Provider | Often chosen for | Noted traits | Free tier (snapshot) |
| --- | --- | --- | --- |
| Proton Mail | Privacy and a wider ecosystem | Swiss jurisdiction, zero-access encryption, VPN and calendar | 500 MB of mail, raised to 1 GB after a starter checklist in the first 18 days. 150 messages a day. |
| Tuta | An encrypted free tier | German jurisdiction, encryption of body, subject, and contacts, post-quantum by default. A custom domain is paid only. | 1 GB |
| Mailfence | OpenPGP | Belgian jurisdiction, native PGP, calendar and documents. A custom domain and IMAP start on a paid plan. | 500 MB of mail and 500 MB of documents |
| Zoho Mail | A free custom domain | Ad-free option, one own domain on the free plan. Web only. | 5 GB per user, up to 5 users, and not in every region |
| Fastmail | Speed and power-user features | Independent, fast UI, JMAP. A custom domain is on the paid plans, not the cheapest one. | A trial of up to 30 days, then a paid plan |

Also mentioned, without a full comparison: Mailo (French, GDPR), Runbox, Soverin, and Thundermail (Thunderbird team, invite-only beta at the time of the export).

## The gap

- No single desktop app covers choose, move, forward, discover, guided update, notify, monitor, and retire.
- The closest guided update (Murena) only works inside that vendor's OS and workspace.
- Discovery tools stop at a list. The slow part, changing the address on each service, stays a spreadsheet.
- Importers lock the move to one provider's own tool.

Dealphabet's first plugin is that missing journey, with the user free to pick the destination. Account changes stay guided rather than automated until that question is decided. See [the plugin's open questions](../plugins/degoogle-gmail/open-questions.md).
