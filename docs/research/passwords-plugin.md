# Passwords and authenticators plugin research

Research for the third plugin, done 2026-12-13: move saved passwords out of browsers into a password manager the user picks, move two-factor codes out of a big vendor's authenticator, then remove both from where they were. Ken's choices on 2026-12-13 are under [Decided](#decided). Tool and menu behavior is a snapshot from that day. It extends candidate 4 in [next-plugin.md](next-plugin.md), which rated passwords "a short job with the most sensitive data". The proposal below answers that by making it a journey with a long, optional tail.

## What the user is moving

| What | Where it sits today | Can it leave as a file? |
| --- | --- | --- |
| Passwords | Chrome and Google Password Manager, Firefox, Safari and Apple Passwords, Edge, Brave, Vivaldi, Opera | Yes, a plain CSV from each desktop browser |
| Passkeys | Google Password Manager, Apple Passwords, some managers | No. Only app to app through the OS (FIDO CXP), on phones and Apple devices |
| Authenticator codes (TOTP) | Google Authenticator, Microsoft Authenticator, Authy, Apple Passwords | Google: batches of QR codes. Apple: a column in its CSV. Microsoft and Authy: no export at all |
| Cards and addresses | Browser autofill | Not in the password export. They stay behind unless the user moves them by hand |

## Browser exports

Every desktop browser exports a plain CSV after the computer's password or the browser's own. None exports passkeys, cards, or addresses.

| Browser | Where | Columns |
| --- | --- | --- |
| Chrome, Brave, Vivaldi, Opera, Edge | Password manager settings, Export passwords (`chrome://password-manager/settings` and its siblings) | `name,url,username,password,note` (Chromium) |
| Firefox desktop | about:logins, the ⋯ menu, Export Passwords | `url,username,password,httpRealm,formActionOrigin,guid,timeCreated,timeLastUsed,timePasswordChanged` |
| Apple Passwords (macOS 15+) | File, Export All Passwords to File. Safari's own export is a ZIP with the same CSV | `Title,URL,Username,Password,Notes,OTPAuth` |

- **Phones.** Chrome on Android exports a CSV. Firefox on Android and Edge on phones cannot export, so the user syncs to a desktop and exports there. Passwords saved only on a phone must sync first.
- **Known gaps.** Chrome app logins look like `android://<hash>@<package>/`. Firefox marks HTTP sign-ins with `httpRealm`. Notes hold commas, quotes, and new lines, so the reader needs a full CSV parser. Apple leaves out Wi-Fi passwords, shared groups, and Sign in with Apple. An Apple export on macOS 15 can fail silently while iCloud sync is broken.

## Destinations

| Manager | Chrome CSV | Firefox CSV | Apple CSV | Takes TOTP from a file |
| --- | --- | --- | --- | --- |
| Bitwarden | Direct | Direct | Direct | Yes, from `OTPAuth` |
| 1Password | Direct | Direct, on the web | Direct | Not documented |
| Proton Pass | Direct | Direct | Direct | Not documented |
| KeePassXC | Column mapping wizard | Same | Same | Reported to map a column |
| Apple Passwords | Needs Apple's headers | Same | Native | Yes |

- **Duplicates.** Bitwarden does not deduplicate, and importing two browsers' files, or one file twice, gives duplicates. The same site with two usernames is real data, not a duplicate.
- **Passkeys over CXP.** Apple (iOS and macOS 26), Google Password Manager on Android 14+, Bitwarden, 1Password (export, phones only), and Dashlane take part. Proton Pass and KeePassXC do not. Windows and Linux have no OS-level CXP, so on our three desktop platforms a passkey move is a guided step on a phone or a Mac, or a new passkey per site.

## Authenticators

| App | Export | Vendor cloud, and how to end it |
| --- | --- | --- |
| Google Authenticator | Transfer codes, Export: QR codes of about ten accounts each (`otpauth-migration://`, base64 protobuf) | Sync to the Google Account, not end-to-end encrypted when found in 2023. "Use without an account", then delete the service from the account |
| Microsoft Authenticator | None, by design | Backup to iCloud, or a Microsoft account moving to Google One in January 2027. Turning backup off deletes it |
| Authy | None, and the desktop app ended in 2024 | Delete the tokens, turn off backups and multi-device, then delete the account, only after every site is moved |
| Apple Passwords | `OTPAuth` column in its CSV, or CXP | iCloud Keychain |

- **Where they can go.** Ente Auth, 2FAS, Aegis, Proton Authenticator, and Bitwarden Authenticator all scan Google's export QR themselves. So the plugin never needs to read a TOTP secret: the new app scans the old app's screen.
- **No export means re-enrolling.** For Microsoft and Authy, each site is visited: add the new app, test a code, save the recovery codes, then remove the old one. That is a per-site checklist, which is the shape the shell is built for.

## Removal

- **Chrome and Google.** Password Manager settings, "Delete all Google Password Manager data" removes passwords and passkeys from the account. Then turn off "Offer to save passwords and passkeys". Do not use "Delete browsing data" for this: with sync on, it wipes every synced device without the check above.
- **Firefox.** about:logins, Remove All Passwords. The delete syncs, but there are reports of logins left on phones. Turning off the sync choice does not delete copies already on other devices.
- **Apple.** Deleted items wait 30 days in Deleted, so it is emptied too. Turning off iCloud Keychain leaves the local copies.
- **Edge.** No delete-all. Deleting while signed in clears synced devices. Reset sync data clears the server copy (community answer).
- **Before any of these,** the plugin checks that passkeys, cards, and addresses are moved or knowingly left.

## Risks

- **The export file is the most sensitive file the user will ever hold.** It lands in Downloads, or in iCloud Drive from an iPhone, and backup tools copy it. Deleting it on an SSD or a synced folder is not a secure wipe. The guide says: export into a folder that is not backed up or synced, import, delete, empty the trash.
- **Reading a browser's own store is what password stealers do.** Bitwarden's direct import does it and gets flagged by security tools. Chrome's App-Bound Encryption on Windows exists to stop it. The plugin must never do it.
- **Menus change.** Each browser and manager guide needs a source link and a checked date, like Uplink's guides, and upkeep.

## Proposal

### Name

In the shared metaphor, Uplink and Downlink are radio links. Name checks are one search each, not a trademark search (method in [naming.md](naming.md#how-a-name-is-checked)).

| Name | Meaning | Collision in security or identity |
| --- | --- | --- |
| **Crosslink** (recommended) | The link between two craft. Here, from the browser to the manager. Completes Uplink, Downlink, Crosslink | None found. Nearest is "Cross Identity" |
| Transponder | What answers "who are you" for a craft | None found |
| Rendezvous | Two craft meeting to pass cargo | None found |
| Airlock, Callsign, Keystone, Tether, Beacon | | Taken in security: Airlock IAM, Callsign authentication, OpenStack Keystone, Tether's PearPass, Cobalt Strike Beacon |

Line under the name: "Move your passwords and two-factor codes to apps you choose." No company name in the plugin name, since it covers many browsers. Story prefix: `PW-`.

### Phases

```mermaid
flowchart LR
  where[Where your logins are] --> choose[Choose a manager]
  choose --> setup[Set it up]
  setup --> export[Export each browser]
  export --> import[Import]
  import --> check[Check it landed]
  check --> passkeys[Passkeys]
  passkeys --> wipe[Delete the export files]
  wipe --> codes[Move two-factor codes]
  codes --> remove[Remove from browsers and clouds]
  remove --> strengthen[Strengthen, site by site]
```

| Block | Phases | What the user gets |
| --- | --- | --- |
| Prepare | Where your logins are, choose a manager, set it up | A tick list of browsers, phones, and authenticator apps. A comparison of managers that stands on its own, like Uplink's providers. Setup of the manager and its browser extension |
| Move | Export each browser, import, check it landed, passkeys, delete the files | One guide per browser and per browser-to-manager pair. A count per file to compare with the manager. A passkey step per source. A last step that confirms each export file is gone |
| Two-factor | Per authenticator app | Transfer by QR where the app allows it, or a per-site re-enrol checklist with "save your recovery codes". Then end the vendor's cloud copy |
| Clean up | Remove from each browser and its cloud | The checks for passkeys, cards, and addresses first, then the delete, then turning off "offer to save" |
| Strengthen | Optional, any time, over weeks | A per-site checklist from the export (site and username only): reused passwords to change, two-factor to turn on for important sites, accounts to close. Sites can go to Uplink (still on Gmail) or Downlink (ask or delete) |

Strengthen is what makes it a journey rather than an afternoon, and it is where Uplink's "out of scope: changing passwords, enabling two-factor" lands.

### How it handles secrets (recommended: reads, never keeps)

| Option | What the plugin does with an export | For | Against |
| --- | --- | --- | --- |
| Guide only | Never opens it | Least risk | No count check, no per-site list, no reuse check: little more than a web page |
| **Reads, never keeps** (recommended) | Opens it once, in memory, if the user picks it. Keeps sites, usernames, the browser, and which entries share a password, as group numbers. Never a password, a note, or a code | A landing check, the Strengthen list, duplicates across browsers shown | The app holds every password in memory for a moment. Needs its own threat-model rows and tests |
| Converts | Also writes a merged, deduplicated file for the manager | Fixes Bitwarden's duplicates | Writes one more plaintext file, which the plugin then has to make sure is deleted |

In every option: nothing reads a browser's own store, no secret goes to the assistant, a log, SQLite, an export, or a backup, and TOTP secrets are never read (the new app scans the QR).

## Decided

Ken, 2026-12-13:

- This is the next plugin, with all four parts: passwords, two-factor codes, passkeys as a guided step, and Strengthen (D-APP-188).
- Reads, never keeps (D-APP-189).
- Working name Crosslink, story prefix `PW-`, until Ken's own search of the name (D-APP-188).
- Every desktop browser in the first pass. Apple Passwords and Safari are tested on a Mac.

## Checklist before Step 1

### Decisions for Ken

- [x] This is the next plugin (D-APP-188).
- [x] Scope: passwords, two-factor codes, passkeys as a guided step, and Strengthen.
- [x] Secret handling: reads, never keeps (D-APP-189).
- [ ] Name: Ken's own search of Crosslink before it is final (naming.md, step 4).
- [x] First-pass sources: every desktop browser.
- [ ] First-pass managers in the comparison, and whether the list stays neutral as Uplink's providers do.
- [ ] Assistant: none on this plugin, or help text only, never an export.

### Research left

- [ ] Firefox's menu labels by hand (Mozilla's pages refused automated fetches).
- [ ] Whether Google Password Manager on desktop can export passkeys yet.
- [ ] Trademark lines for Chrome, Firefox, Safari, and Edge in guides, as Uplink does for Gmail.
- [ ] Which important sites support TOTP or passkeys, for Strengthen (a shipped list, like Uplink's catalog).

### Setup, once decided

- [ ] Add the area to `areas` in `.workflow/config.json`, and `docs/plugins/<id>/` with its overview.
- [ ] A row in the Areas table in `build-order.md`.
- [ ] Rows in `docs/README.md`, and Q-070 updated in `open-questions.md`.
- [ ] Roadmap: "Move your passwords out of Chrome" moves from Ideas to Next. The catalog's Coming later list follows in the plugin's first chunk, since it is app code with a test.

### Carried into later steps

- [ ] Step 1: stories with `Risk: high` lines on every secret, and the blind designer's story check.
- [ ] Step 2: frames in the Nebula look, reusing the guide, checklist, and comparison pieces.
- [ ] Step 3: threat-model rows for the export file and secrets in memory (a CSV-to-parser boundary under SEC-PARSE, no secret past memory), a core command to read a chosen file once and keep nothing, and hand-over kinds to and from Uplink and Downlink.
- [ ] Step 3: synthetic exports in each browser's format, with edge fixtures (quotes and new lines in notes, `android://` entries, `httpRealm`, the same site twice, the same password on many sites, a huge file), and a synthetic Google migration QR.
- [ ] Platform: Apple Passwords and Safari test only on a Mac, so they wait with CH-94.

## Sources

- [Chrome: export passwords](https://support.google.com/chrome/answer/13068232?hl=en), and [delete Password Manager data](https://support.google.com/chrome/answer/95606?hl=en)
- [Bitwarden's Chrome importer](https://raw.githubusercontent.com/bitwarden/clients/main/libs/importer/src/importers/chrome-csv-importer.ts) and [Safari importer](https://raw.githubusercontent.com/bitwarden/clients/main/libs/importer/src/importers/safari-csv-importer.ts)
- [Firefox's export test, for its columns](https://searchfox.org/firefox-main/source/toolkit/components/passwordmgr/test/unit/test_module_LoginExport.js)
- [Apple Passwords: export](https://support.apple.com/guide/passwords/mchl35b12625/mac), [Safari: export browsing data](https://support.apple.com/guide/safari/ibrwebf10132/mac)
- [Edge: export passwords](https://support.microsoft.com/en-us/edge/export-passwords-in-microsoft-edge)
- [Bitwarden: import data](https://bitwarden.com/help/import-data/), [1Password: import from Chrome](https://support.1password.com/import-chrome/), [Proton Pass: import from Chrome](https://proton.me/support/pass-import-chrome), [KeePassXC import and export](https://raw.githubusercontent.com/keepassxreboot/keepassxc/develop/docs/topics/ImportExport.adoc)
- [FIDO Credential Exchange Format](https://fidoalliance.org/specs/cx/cxf-v1.0-ps-errata-20260309.html), [Bitwarden on passkey portability](https://bitwarden.com/blog/security-vendors-join-forces-to-make-passkeys-more-portable-for-everyone/)
- [Google Authenticator: transfer codes](https://support.google.com/accounts/answer/1066447?hl=en), [sync not end-to-end encrypted](https://www.macrumors.com/2023/04/27/google-authenticator-cloud-sync-no-e2e)
- [Microsoft Authenticator backup](https://support.microsoft.com/authenticator/back-up-your-accounts-in-microsoft-authenticator), [no export](https://learn.microsoft.com/en-us/answers/questions/5939094/how-to-export-data-from-microsoft-authenticator)
- [Authy: no import or export](https://support.twilio.com/hc/en-us/articles/19753420684059-Export-or-Import-Tokens-in-the-Authy-app-Not-Supported), [delete an Authy account](https://support.twilio.com/hc/en-us/articles/19753637053595-How-to-Delete-an-Authy-Account)
- [Ente Auth import](https://ente.com/help/auth/migration/import), [2FAS imports](https://2fas.com/support/2fas-auth-mobile-app/which-imports-are-supported-in-the-2fas-app/), [Proton Authenticator import](https://proton.me/support/import-2fa-codes), [Aegis](https://github.com/beemdevelopment/Aegis)
- [Chrome App-Bound Encryption](https://security.googleblog.com/2024/07/improving-security-of-chrome-cookies-on.html)
- Name checks: [Airlock IAM](https://www.airlock.com/en/secure-access-hub/components/iam), [Callsign](https://www.callsign.com/about), [OpenStack Keystone](https://docs.openstack.org/security-guide/identity.html), [PearPass by Tether](https://mojoauth.com/news/tether-launches-pearpass-a-secure-peer-to-peer-password-manager)
