# Crosslink

Move your passwords and two-factor codes to apps you choose. The third plugin, and a built-in one: its screens and its logic ship with the app.

It takes saved passwords out of every desktop browser, and passkeys and two-factor codes out of the vendors that hold them. They go into a password manager and an authenticator the user picks. Then it removes them from where they were.

A crosslink is the link between two craft. Here it carries the user's sign-ins from the browser to the manager, and it completes Uplink and Downlink. Story prefix: `PW-`, for passwords. Stories are in [user-stories.md](user-stories.md). Flows are in [user-flows.md](user-flows.md). The research behind it is in [passwords-plugin.md](../../research/passwords-plugin.md), and the choices so far are D-APP-188 to D-APP-190 and the `D-PW-` decisions.

## Purpose

The user can move every saved sign-in out of the browsers and big vendors without a forum thread per browser, then make the important ones stronger over the following weeks.

Browsers and managers already export and import. What people lose is the rest:

- which browser still holds passwords, and whether the import landed
- the plain export file left in Downloads
- the passkeys and codes that never were in that file
- the cloud copy that outlives the browser
- the reused password on the bank

The plugin remembers all of that. The user does the part only they can do: exporting, importing, and signing in to each site.

## Who it is for

The everyday user described in [personas](../../app/personas.md). They know they "save passwords in Chrome" and have heard they should use a password manager. The power user gets the same journey, with KeePassXC and a file of their own in reach. The journey is completable with the AI assistant off and with no model downloaded.

## Phases

```mermaid
flowchart LR
  where[Where your sign-ins are] --> manager[Choose a manager]
  manager --> setup[Set it up]
  setup --> export[Export a browser]
  export --> bring[Bring the export in]
  bring --> import[Import it]
  import --> check[Check it landed]
  check --> passkeys[Passkeys]
  passkeys --> wipe[Delete the export]
  wipe --> codes[Move two-factor codes]
  codes --> leftovers[What stays behind]
  leftovers --> sso[Sites signed in with another account]
  sso --> remove[Remove from the browser]
  remove --> clouds[End the old clouds]
  clouds --> sites[Strengthen, site by site]
```

The move runs per source, not once for the whole journey: Chrome can be removed while Firefox still waits to be exported. The user can pause anywhere, and add a source at any time.

| Phase | What the user gets |
| --- | --- |
| Where your sign-ins are | A tick list of browsers, phones, and authenticator apps, each a source with its own row. |
| Choose a manager | Bitwarden, KeePassXC, and Proton Pass side by side, or one they already use. |
| Set it up | A guide to create the manager's account or file, keep its recovery details, and add its browser extension. |
| Export a browser | The steps for that browser on this computer, and where to save the file so it is not backed up or synced. |
| Bring the export in | Optional. The plugin reads the file once, counts it, and keeps only the sites and usernames, never a password. |
| Import it | The steps for that file into that manager. |
| Check it landed | The count from the file beside the count the user reads in the manager. |
| Passkeys | Per source: move them where a phone or a Mac can, or make a new passkey on each site. |
| Delete the export | A confirmed delete of the file, and the copies a backup or sync may have made. |
| Move two-factor codes | Into a separate authenticator or the manager's own codes. By QR where the old app allows it, otherwise site by site. |
| What stays behind | A check for passkeys, cards, and addresses before anything is removed. |
| Sites signed in with another account | The sites that use Google, Apple, or Facebook to sign in, found from each provider's list and added by hand. |
| Remove from the browser | The browser's own delete, for this computer and its cloud, and turning off its offer to save passwords. |
| End the old clouds | Google Authenticator's sync, Microsoft Authenticator's backup, and an Authy account, ended once nothing depends on them. |
| Strengthen | The sites from the exports, important ones first: reused passwords to change, two-factor or a passkey to turn on, accounts to close. |

The plugin's overview groups the phases into four blocks:

| Block | Phases inside it |
| --- | --- |
| Prepare | Where your sign-ins are, choose a manager, set it up, where codes go (D-PW-009) |
| Move | Export, bring in, import, check, passkeys, delete the export, two-factor codes |
| Clean up | What stays behind, sites signed in with another account, remove from the browser, end the old clouds |
| Strengthen | The sites, site by site, over weeks |

## Data it keeps

All of it stays on the machine, and the user can delete it (APP-08).

- The sources the user ticked, with a name they give each, such as "Chrome, work profile".
- The manager and the authenticator they chose.
- Per source: each phase's status and date, and the count from its export.
- Per site: its address, the usernames seen for it, the sources that held it, whether it shared a password with another site, a star, and each Strengthen status.
- Per authenticator: how its codes move, and the sites still to move by hand.

It never keeps a password, a note from an export, a two-factor secret, a passkey, a recovery code, or anything made from a password that could be checked against a guess. It never keeps the export file or a copy of it.

## In scope

- Chrome, Edge, Brave, Vivaldi, Opera, Firefox, Safari, and Apple Passwords, on the computer the app runs on.
- A phone's saved passwords, by syncing them to a desktop browser first.
- Bitwarden, KeePassXC, and Proton Pass, and a manager the user already uses.
- Google Authenticator, Microsoft Authenticator, Authy, and Apple Passwords' codes, into Ente Auth, 2FAS, Aegis, Proton Authenticator, or the manager's own codes.
- Passkeys, as a guided step per source.
- Sites the user signs in to with Google, Apple, or Facebook, added by hand.
- A per-site Strengthen list, with a shipped list of important sites and each one's two-factor and passkey support.
- Sending sites to Downlink, to ask what a closed account held.

## Out of scope for this plugin

- Reading a browser's own password store, or any file the user did not pick. That is what password stealers do.
- Holding, showing, or writing a password, a note, a code, or a passkey. The manager holds them.
- Creating the manager's account, or importing for the user.
- Signing in to a site, or changing a password, a two-factor setting, or an account for the user.
- Judging how strong a password is, or checking it against known breaches. The chosen manager does both.
- Generating passwords.
- A phone app. Phone steps are guides.
- Work or school accounts an employer manages.
- Payment cards and addresses, beyond saying they stay behind.

## AI

Optional, and off unless the user has turned it on in app settings. With AI on, the assistant answers questions about the step on screen and its guide (D-PW-004). It never sees an export, a site, a username, or a count. Its written path with AI off is the step help and the guide.

## Backlog, not this pass

- A shared family move.
- More managers in the comparison, such as 1Password and Apple Passwords, which are offered today as one the user already uses.
- Sites still on the old Gmail address, sent to Uplink. Uplink receives nothing yet.
- A reminder, months later, to read a fresh export and catch passwords the browser saved again.
