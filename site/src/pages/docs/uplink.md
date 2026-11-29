---
layout: ../../layouts/Doc.astro
title: Your first move with Uplink
description: Move your email off Gmail with Uplink, from bringing in your mail to retiring Gmail.
order: 2
---

Uplink moves your email off Gmail in four parts: Prepare, Move, Accounts, and Finish. Its overview shows where each one stands and suggests the next. You can do them in any order a part allows, and stop between any two steps. Gmail is not changed.

## Prepare

1. **Bring in your mail.** Download a Google Takeout archive and pick its files: no password is needed. Or, under Advanced, read Gmail over IMAP with an app password, kept in your system's keychain.
2. **See the size of the job.** How much mail, and about how many services are tied to your address.
3. **Choose a provider.** Each one is listed with its privacy, price, own domain, encryption, and storage. Nothing is scored: you pick.
4. **Set up the new account** on the provider's own site, and tell Uplink its address.

![Choosing a provider, each with the same five facts.](../../../../media/uplink-provider-dark.png)

## Move

- **Mail.** For a provider Uplink can write to, it copies your folders into the new mailbox, with its password. For the others, it saves your mail as a file you import on the provider's own page. [The Uplink page](/uplink/) says which is which.
- **Contacts and calendars.** Saved as files you import, or skipped.
- **Check the copy.** Uplink counts what arrived, and says where the counts differ.
- **Forward new mail,** so mail sent to Gmail still reaches you, and **review your filters and labels** to set up again.

## Accounts

A scan of your mail finds the services tied to your old address. The checklist puts finance, government, and health first, with the reasons on each row, and you can reorder it.

- Open a service to see its guide for changing your email, if there is one, then mark what you did: changed, unsubscribed, deleted, or skipped.
- Write your own guide for a service, or, with your own Claude key, have Uplink look up guides for the services you tick, within a cap you set. Each arrives marked Not checked.
- **Tell your contacts** sends one email to each person you pick, from your new mailbox, after you confirm.

![The checklist, with a service's guide and its status.](../../../../media/uplink-accounts-dark.png)

## Finish

- **Watch for services you missed,** from a newer Takeout or the mail Gmail forwards.
- **Take a final Takeout backup,** or skip it after a warning.
- **Retire Gmail:** keep it dormant with forwarding on, or open Google's own page to delete it. Freeorbit deletes nothing itself.

![Finish: the watch, the backup, and retiring Gmail.](../../../../media/uplink-finish-dark.png)
