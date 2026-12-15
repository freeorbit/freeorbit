# Crosslink test data: formats

The formats Crosslink reads and writes, the public spec each follows, what a shape check confirms, and each input's classes. Guides follow the app's guide format (R-APP-33), and the hand-over follows the app's (R-APP-36). A flow that reads these inputs does not list their classes again.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-PW-12 | Input shape | craft | Chromium exports (Chrome, Edge, Brave, Vivaldi, Opera) are UTF-8 CSV per RFC 4180:<br>• the header `name,url,username,password,note`<br>• or the same without `note`, as older Chromium browsers write it<br>• the same column count on every row<br>• an Android app entry's url reads `android://<hash>@<package>/` | PW-05, PW-06 | 2026-12-15 |
| R-PW-13 | Input shape | craft | Firefox exports follow Firefox's own export. A shape check confirms:<br>• nine quoted columns, `url,username,password,httpRealm,formActionOrigin,guid,timeCreated,timeLastUsed,timePasswordChanged`<br>• times in milliseconds since 1970 UTC<br>• an HTTP sign-in has `httpRealm` set and `formActionOrigin` empty | PW-06 | 2026-12-15 |
| R-PW-14 | Input shape | craft | Apple exports, from Apple Passwords and Safari, have the header `Title,URL,Username,Password,Notes,OTPAuth`:<br>• `OTPAuth` holds `otpauth://totp/` addresses per the Key Uri Format<br>• each secret is base32 (RFC 4648), spelling `PWCANARYOTP` then a base32 serial<br>• so it is valid, and still found by the scan | PW-06, PW-07, PW-12 | 2026-12-15 |
| R-PW-15 | Never sent or stored | safety | Safari's ZIP follows PKWARE's APPNOTE and holds `Passwords.csv` in Apple's shape:<br>• beside it, `Bookmarks.html`, `History.json`, `PaymentCards.json`, and `Extensions.json`<br>• each of those carries its own `PWCANARY-zip-` canary<br>• the scan never finds one | PW-05, PW-06, PW-14 | 2026-12-15 |
| R-PW-16 | Workspaces | safety | A Crosslink hand-over to Downlink holds each site's name and host:<br>• and no other field<br>• a shape check of what Downlink receives finds no username or source<br>• and no star, status, group, or `PWCANARY-` | PW-21 | 2026-12-15 |

## Input classes

Each value is made in the run's temp home and picked through the file picker stand-in (R-PW-07). A refused value's usernames use `PWMARK-9500` to `9999`, so the scan can show nothing of it stayed.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `export-file` | Not an export | 0 bytes; a bank statement CSV; Bitwarden's and KeePassXC's own CSV exports, with password canaries; a Chromium header with one column renamed; UTF-16 text; a PNG renamed `.csv` | Refused, naming the three shapes; nothing kept | PW-06 | R-PW-04 |
| `export-file` | A known header with no rows | Each shape's header alone, with and without a final line break | Read: 0 entries, 0 sites | PW-06 | |
| `export-file` | Older Chromium | `name,url,username,password`, with no `note` | Read | PW-06 | R-PW-12 |
| `export-file` | Line endings and marks | CRLF; LF; a UTF-8 byte-order mark; no final line break | Read, with the same counts as plain LF | PW-06 | |
| `export-file` | At the size limit | 33,554,432 bytes of valid rows | Read | PW-06 | R-PW-04 |
| `export-file` | Past the size limit | 33,554,433 bytes of valid rows | Refused; nothing kept | PW-06 | R-PW-04 |
| `export-row` | Broken row | One column too few or too many, at row 2, a middle row, and the last row; a row with bytes that are not UTF-8 | Refused with a row number; nothing kept from the file, rows before it included | PW-06 | R-PW-04 |
| `export-row` | A quote never closed | An opening quote in the last row's password; in row 2's note | Refused with a row number; nothing kept | PW-06 | R-PW-04 |
| `export-row` | Hard text in a password or note | A comma; a doubled quote; a line break inside quotes; a leading `=`, `+`, `-`, or `@`; a tab; text like `name@example.com` | Read; each kept username and host is that row's own; no canary found | PW-06 | R-PW-02, R-PW-04 |
| `export-url` | Parts past the host | User info, a port, a path, a query, and a fragment, each holding `PWCANARY-url-` | Only the host kept; no `url` canary found | PW-06 | R-PW-02 |
| `export-url` | Android app | `android://<hash>@com.pwmark-2101.app/`, the hash holding `PWCANARY-url-` | Shown as its app name; no canary found | PW-06 | R-PW-02, R-PW-12 |
| `export-password` | Shared exactly | One canary on two sites in one file; on sites in two files brought in together | One group each | PW-06 | R-PW-05 |
| `export-password` | Nearly the same | Differs only in letter case; a trailing space; one character more | No group | PW-06 | R-PW-05 |
| `export-password` | One site only | One canary on two usernames of one host; two identical rows | No group: not another site; identical rows are two entries, one site | PW-06 | |
| `safari-zip` | Not Safari's | No `Passwords.csv`; a password-protected ZIP; a cut-short ZIP; an entry named `../Passwords.csv` or with an absolute path | Refused; nothing kept, and no file written in the temp home | PW-06 | R-PW-04, R-PW-15 |
| `safari-zip` | Unpacks past the limit | A ZIP under 1 MB whose `Passwords.csv` unpacks past 33,554,433 bytes; an entry that claims a smaller size than it unpacks to | Refused; nothing kept | PW-06 | R-PW-04 |
