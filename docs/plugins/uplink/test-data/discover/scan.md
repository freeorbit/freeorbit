# Discover and categorize: the scan

GM-13 is high risk (outside input). D29 `tiny` with the shipped catalog unless a row says otherwise. The fixtures are in [scan-faults.md](scan-faults.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-discover-ready` shows the explanation: what the scan reads, that deleted mail cannot be found, and add by name; it is not the assistant | GM-13 | |
| A hidden explanation stays hidden after a restart, and comes back when asked | GM-13 | R-106 |
| `gmail-discover-scanned` has 22 rows; none for Ada, Zoë, Moonbeam, Mara herself, `sendgrid.net`, or `blastmail.test` | GM-13 | R-102, R-104 |
| F3's three domains are one row, as are S1's two | GM-13 | |
| Each row's count, first and last year (in Sydney), kinds, and category equal the manifest; F8 shows that Mara wrote to them | GM-13 | R-67, R-102 |
| No row shows a domain, address, subject, body, or canary | GM-13 | R-21 |
| F7 has no invoice kind | GM-13 | R-103 |
| `gmail-discover-paused` keeps its rows; after resume, counts equal the manifest and none is doubled | GM-13 | R-38 |
| Progress moves through `large` | GM-13 | |
| After the scan, the archive is unchanged and no stand-in logged a request | GM-13 | R-32, R-94 |
| Over IMAP (D28), the stand-in log holds header fetches only and no write | GM-13, GM-26 | R-33, R-100 |
| Scanning D27 `empty` gives 0 rows; the explanation and add by name are still offered | GM-13, GM-32 | |
| All of the above with AI off and no model | GM-13 | R-27 |
