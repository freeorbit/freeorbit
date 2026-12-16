# Crosslink test data: core

The rules every Crosslink flow area shares. Crosslink cites the app's rules and does not restate them.

They are: invented people at reserved domains (R-APP-01), a temp home per run (R-APP-06), stand-ins and their names (R-APP-08, R-APP-09), seeds (R-APP-12), a fixed today (R-APP-13), the cross-read test (R-APP-18), shipping (R-APP-21), "nothing changes" (R-APP-40), kills (R-APP-42), and the model stand-in's record (R-APP-44). Its own rules guard against a sign-in leaking or a file being lost.

## Rules

| ID | Category | Type | Rule | Stories | Accepted | By |
| --- | --- | --- | --- | --- | --- | --- |
| R-PW-01 | Never sent or stored | safety | No real export, browser password store, authenticator backup, or transfer QR is used or committed; each export is made from its dataset in the run's temp home | PW-05, PW-06, PW-23 | 2026-12-15 | |
| R-PW-02 | Data markers | craft | What the plugin must not keep is a canary, `PWCANARY-<kind>-NNNN`:<br>• each password, note, and two-factor secret (`pass`, `note`, `otp`)<br>• the user info, path, query, and fragment of each export URL (`url`)<br>• each card and address field (`card`), never a Luhn-valid number<br>• never a real or common password<br>• a shared password is one canary on two or more entries | PW-06, PW-14, PW-19, PW-23 | 2026-12-15 | |
| R-PW-03 | Data markers | craft | What the plugin may keep or show carries `PWMARK-NNNN`, or `pwmark-nnnn` in a host:<br>• source names, export file and folder names, and usernames<br>• account names typed from an old app, and sites added by hand<br>• invented hosts under `.test`<br>• never `DLPH-`, `DLCANARY-`, `APPMARK-`, or `APPCANARY-` (R-APP-07)<br>• none in the shipped build (R-APP-21) | PW-02, PW-06, PW-13, PW-15, PW-21, PW-22, PW-24 | 2026-12-15 | |
| R-PW-04 | Never sent or stored | safety | A canary scan finds no `PWCANARY-`:<br>• after each bring-in, read or refused<br>• after a kill mid-read (R-APP-42), and at each state's end<br>• in the plugin's storage, app logs, temp files, and the trash stand-in<br>• in any backup or export the app writes<br>• in every stand-in's record | PW-06, PW-08, PW-10, PW-23, PW-24 | 2026-12-15 | |
| R-PW-05 | Never sent or stored | safety | The same scan finds none of these for any password canary:<br>• its MD5, SHA-1, or SHA-256, in hex or base64<br>• the first five hex characters of its SHA-1, which a breach lookup sends | PW-06, PW-19, PW-23 | 2026-12-15 | |
| R-PW-06 | Never sent or stored | safety | No Crosslink step makes a lookup the stand-in resolver records (R-APP-09):<br>• with AI off and no model downloaded, none<br>• with AI on, only the model stand-in's name | PW-01 to PW-24 | 2026-12-15 | CH-103 |
| R-PW-07 | Never sent or stored | safety | Stand-in browser stores sit where browsers keep them, holding `PWCANARY-store-` canaries:<br>• Chromium's `Login Data` and Firefox's `logins.json`<br>• a file reaches the plugin only through the file picker stand-in<br>• the scan never finds a `store` canary | PW-02, PW-06 | 2026-12-15 | CH-98 |
| R-PW-08 | Stand-ins | craft | Exports sit only in the stand-in Downloads, synced folder, and trash, beside decoys:<br>• a near name, and the same name in another folder<br>• an older export of the same source<br>• after any delete, each decoy is unchanged (R-APP-40) | PW-02, PW-10, PW-23 | 2026-12-15 | |
| R-PW-09 | Stand-ins | craft | The file picker and the URL opener are stand-ins that record what they were given:<br>• no URL opened holds a `PWMARK-` or `PWCANARY-`<br>• each comes from shipped data or a `.test` host | PW-05, PW-09, PW-10, PW-13, PW-15, PW-16, PW-20, PW-21 | 2026-12-15 | |
| R-PW-10 | Never sent or stored | safety | Source-removal fixtures give each of the source's sites one reason to stay, or none:<br>• another source, a star, a task, or sent to Downlink<br>• after the removal, the source's name and its files are found nowhere<br>• nor each leaving site's host and usernames | PW-02 | 2026-12-15 | CH-99 |
| R-PW-11 | Stand-ins | craft | Real names are labels only:<br>• the browsers, managers, and authenticators the stories name<br>• Google, Apple, and Facebook as sign-in providers<br>• exports may hold real public hosts, so the important list can group them<br>• beside them, invented `.test` hosts for sites not on it<br>• no test opens or looks up a real host (R-PW-06, R-PW-09) | PW-02, PW-03, PW-11, PW-15, PW-18, PW-20 | 2026-12-15 | |

## Sources

The public documents the generated data follows. No test fetches them.

| Source | What the data takes from it | Rules |
| --- | --- | --- |
| RFC 4180, CSV | Quoting, doubled quotes, and line breaks inside a quoted field | R-PW-12, R-PW-13, R-PW-14 |
| RFC 3986, URI syntax | An address's parts: user info, host, port, path, query, fragment | R-PW-02 |
| Chrome's, Firefox's, and Apple's help pages on exporting passwords | Each export's columns, file name, and default folder | R-PW-12 to R-PW-15 |
| Key Uri Format, google-authenticator wiki | The `otpauth://totp/` addresses in Apple's `OTPAuth` column | R-PW-14 |
| RFC 4648, base32 | The secret inside each `otpauth` address | R-PW-14 |
| PKWARE APPNOTE | Safari's ZIP | R-PW-15 |
| The shipped manager, authenticator, and important-site data | Real names and real public hosts, as labels only | R-PW-11 |

## Personas

Both are invented, at reserved domains (R-APP-01), each in their own temp home (R-APP-06). Every Crosslink state runs with AI off and no model downloaded unless it says otherwise (R-PW-06).

| Persona | Who | System | Sources, as named | Picks |
| --- | --- | --- | --- | --- |
| Tamsin Vale | The everyday user. One address, `tamsin.vale+PWMARK-0100@example.com`, on most sites | Windows | `Chrome, home PWMARK-0001`, `Chrome, work profile PWMARK-0002`, `Edge PWMARK-0003`, `Android phone PWMARK-0004`, `Google Authenticator PWMARK-0005`, `Authy PWMARK-0006` | Bitwarden; Ente Auth for codes |
| Oren Lisk | The power user. `oren+PWMARK-0300@example.org` and the handle `PWMARK-0301` | macOS | `Firefox PWMARK-0010`, `Brave PWMARK-0011`, `Safari PWMARK-0012`, `Apple Passwords PWMARK-0013`, `iPhone PWMARK-0014`, `Microsoft Authenticator PWMARK-0015` | KeePassXC, with its own codes |

The system is a run setting, so a persona can run on another system, as `pw-off-mac` does.

## Size profiles

Default seed `0x5057`. A seed changes the values, never the counts. Entries per export:

| Profile | Use | Chrome home, work profile, Edge | Firefox, Brave, Safari, Apple Passwords |
| --- | --- | --- | --- |
| `small` | The default: tests and journey states | 14, 6, 5 | 10, 8, 12, 12 |
| `medium` | Screens and walks by hand | 220, 45, 60 | 140, 90, 180, 180 |
| `large` | Long lists and big counts | 1,500, 200, 400 | 1,000, 400, 900, 1,000 |

`large` keeps each person's invented hosts inside their marker range in DS-PW-01. The size-limit files are input classes ([formats.md](formats.md)), made on their own, not a profile.
