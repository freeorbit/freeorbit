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
