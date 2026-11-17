# Shared: rules

Shared rules added after 38b. The first ones, R-GM-19 to R-GM-66, are in [core.md](../core.md).

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-89 | Shipping | craft | App screen and end-to-end runs read the shipped catalog without writing to it; fixture catalog v1 and v2 serve unit and tool runs only | GM-16, GM-29, GM-31, GM-32, GM-34 | 2026-11-13 |
| R-GM-91 | Stand-ins | craft | In app runs, every link the user opens, a shipped guide's real https link too, goes to the link stand-in, which logs it and opens nothing | GM-16, GM-31 | 2026-11-13 |
| R-GM-94 | State | craft | Each archive and part is hashed, with its modified time, before the pick and after every Assess and scan step; all must match | GM-01, GM-02, GM-13 | 2026-11-13 |
| R-GM-100 | Stand-ins | craft | Assess and the scan over IMAP use read-only selects and header fetches only.<br>• The stand-in log shows no body section<br>• No STORE, COPY, MOVE, EXPUNGE, APPEND, CREATE, DELETE, or RENAME | GM-13, GM-26 | 2026-11-13 |
| R-GM-101 | Data markers | craft | DS-GM-27, DS-GM-28, and DS-GM-29 use `DLPH-D27-`, `DLPH-D28-`, and `DLPH-D29-`; DS-GM-23 mail inside them keeps `DLPH-D23-` | GM-01, GM-13, GM-26 | 2026-11-13 |
| R-GM-107 | Data markers | craft | DS-GM-30 and DS-GM-32 use `DLPH-D30-` and `DLPH-D32-`; the DS-GM-23, DS-GM-27, and DS-GM-28 mail inside them keeps its own markers | GM-03, GM-04, GM-06, GM-07, GM-08, GM-09, GM-10 | 2026-11-13 |
| R-GM-131 | Data markers | craft | DS-GM-35 to DS-GM-39 use `DLPH-D35-` to `DLPH-D39-`; mail and contacts reused from DS-GM-23, DS-GM-27, DS-GM-28, or DS-GM-29 keep their own markers | GM-11, GM-12, GM-19, GM-20, GM-21, GM-23 | 2026-11-13 |
| R-GM-133 | Stand-ins | craft | The new-provider stand-in refuses and logs any IMAP write, as R-GM-33 does for Gmail, and logs each SMTP envelope and message whole | GM-20, GM-21 | 2026-11-13 |
| R-GM-237 | State | craft | A journey state or fixture uses the smallest source that shows it.<br>• Timed by a stand-in fault, not by data size<br>• `large` is kept for a row about size, parts, or time | GM-07, GM-10 | 2026-11-17 |
