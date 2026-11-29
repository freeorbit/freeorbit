# Security

Freeorbit holds a user's mail passwords, app tokens, and personal data on their own computer, so a security problem matters. Thank you for reporting one privately.

## Reporting a vulnerability

Do not open a public issue. Report it in one of these ways:

- GitHub's private vulnerability reporting: the **Report a vulnerability** button on the repository's **Security** tab.
- Email to **security@freeorbit.org**.

Say what is affected, how to reproduce it, and what an attacker could do with it. Use synthetic data in the report, never a real mailbox or account.

## What happens next

- You get a reply within 7 days, saying whether the problem is confirmed.
- A confirmed problem is fixed in a new release, and the advisory is published on GitHub once that release is out. You are credited, unless you would rather not be.
- Please keep the problem private until the fix is released, or for 90 days, whichever is sooner.

## Supported versions

Only the latest release gets security fixes. The app checks for updates when you allow it, you choose when to install one, and each update's signature is checked before it is installed.

## Scope

In scope: the app, its plugins, the update feed, and the release builds. Out of scope: the services Freeorbit connects to, such as a mail provider. Report those to their owners.
