# Shared: rules

Shared rules added after 38b. The first ones, R-GM-19 to R-GM-66, are in [core.md](../core.md).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-89 | Shipping | craft | App screen and end-to-end runs read the shipped catalog without writing to it; fixture catalog v1 and v2 serve unit and tool runs only | GM-16, GM-29, GM-31, GM-32, GM-34 | 2026-11-13 |
| R-GM-90 | Shipping | craft | A state that needs a shipped guide names the real-domain service and what its guide must have; the build fails, not the screen, when the shipped catalog lacks it | GM-16, GM-31 | 2026-11-13 |
| R-GM-91 | Stand-ins | craft | In app runs, every link the user opens, a shipped guide's real https link too, goes to the link stand-in, which logs it and opens nothing | GM-16, GM-31 | 2026-11-13 |
| R-GM-94 | State | craft | Each archive and part is hashed, with its modified time, before the pick and after every Assess and scan step; all must match | GM-01, GM-02, GM-13 | 2026-11-13 |
| R-GM-100 | Stand-ins | craft | Assess and the scan over IMAP use read-only selects and header fetches only.<br>• The stand-in log shows no body section<br>• No STORE, COPY, MOVE, EXPUNGE, APPEND, CREATE, DELETE, or RENAME | GM-13, GM-26 | 2026-11-13 |
| R-GM-101 | Data markers | craft | DS-GM-27, DS-GM-28, and DS-GM-29 use `DLPH-D27-`, `DLPH-D28-`, and `DLPH-D29-`; DS-GM-23 mail inside them keeps `DLPH-D23-` | GM-01, GM-13, GM-26 | 2026-11-13 |
| R-GM-107 | Data markers | craft | DS-GM-30 to DS-GM-34 use `DLPH-D30-` to `DLPH-D34-`; the DS-GM-23, DS-GM-27, and DS-GM-28 mail inside them keeps its own markers | GM-03, GM-04, GM-06, GM-07, GM-08, GM-09, GM-10 | 2026-11-13 |
| R-GM-108 | Stand-ins | craft | Whether the app writes mail to a provider is the shipped list's flag, or the manifest's in unit runs; no test infers it from a provider's name | GM-04, GM-07, GM-10 | 2026-11-13 |
| R-GM-109 | Shipping | craft | A state that needs a provider names it and its write flag (Fastmail writes, Proton does not); the build fails, not the screen, when the shipped list lacks one | GM-04, GM-06, GM-07 | 2026-11-13 |
| R-GM-130 | Stand-ins | craft | The new provider is DS-GM-39's loopback stand-in at `newmail.example.net`.<br>• A read-only Inbox over IMAP, and SMTP submission<br>• Its `proton` variant opens no port: only files and the user's word | GM-11, GM-20, GM-21, GM-23 | 2026-11-13 |
| R-GM-131 | Data markers | craft | DS-GM-35 to DS-GM-39 use `DLPH-D35-` to `DLPH-D39-`; mail and contacts reused from DS-GM-23, DS-GM-27, DS-GM-28, or DS-GM-29 keep their own markers | GM-11, GM-12, GM-19, GM-20, GM-21, GM-23 | 2026-11-13 |
| R-GM-132 | State | craft | A state that needs Prepare or Move done stores the provider, the new address, and the Move marks as data, and names them; it does not replay those steps | GM-11, GM-19, GM-21, GM-23 | 2026-11-13 |
| R-GM-133 | Stand-ins | craft | The new-provider stand-in refuses and logs any IMAP write, as R-GM-33 does for Gmail, and logs each SMTP envelope and message whole | GM-20, GM-21 | 2026-11-13 |
| R-GM-157 | Stand-ins | craft | DS-GM-39 gains `inbox-drop`, `inbox-flood`, and `imap-auth-refused`; each still refuses and logs every write (R-GM-133) | GM-21 | 2026-11-13 |
