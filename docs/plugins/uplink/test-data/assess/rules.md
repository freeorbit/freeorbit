# Assess: rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-95 | Input shape | Split fixtures use the R-43 name with one stamp per export; one folder also holds another export's parts, and only same-stamp parts join | GM-01 | 2026-11-13 |
| R-96 | Never sent or stored | D27's archive sits in a folder named with `DLPH-D27-CANARY-PATH-<n>`; after Forget, no file in the app home holds it | GM-01, GM-02 | 2026-11-13 |
| R-97 | Stand-ins | The Gmail IMAP stand-in serves D23's mailbox for the same seed and profile, so both doors give the same mail counts and scan rows | GM-02, GM-13, GM-26 | 2026-11-13 |
| R-98 | Stand-ins | The IMAP stand-in accepts one fake app password and refuses any other (R-53), echoing the typed text; it also runs with an untrusted certificate and as plaintext only | GM-26 | 2026-11-13 |
| R-99 | Never sent or stored | After save, the app-password canary is in no plain-text file of the app home, besides R-25's places | GM-26 | 2026-11-13 |
| R-179 | Never sent or stored | Each escaping entry in the path class targets a name holding `DLPH-D27-CANARY-ESCAPE-<n>`, so a run can search outside the app home for it | GM-01 | 2026-11-14 |
| R-180 | Data markers | Values for the `takeout-*`, `mbox`, and `message` classes are built from D27 `tiny`<br>• They use seed `20261028` and carry `DLPH-D27-`<br>• Values for the `gmail-imap` classes come from D28 `tiny` and carry `DLPH-D28-`<br>• No file or journey state is stored for any of them | GM-01, GM-26 | 2026-11-14 |
| R-181 | Stand-ins | The IMAP stand-in can send BYE, or reply `NO [UNAVAILABLE]` with `[ALERT]` text, at a set share of the scan, and can change one folder's UIDVALIDITY between sessions | GM-13, GM-26 | 2026-11-14 |
| R-182 | Input shape | The values of the 4 GiB boundary class are generated on demand, opt-in like `huge`, and never stored | GM-01 | 2026-11-14 |
