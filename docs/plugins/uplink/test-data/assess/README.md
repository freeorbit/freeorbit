# Uplink test data: Assess

Flows: Assess; Advanced options (own domain and the IMAP door)
Covers: GM-01, GM-02, GM-24, GM-26

Bringing in a Takeout archive, the summary, the own-domain note, and the IMAP door, all with AI off and no model. The mail is DS-GM-23's mailbox ([updates/data.md](../updates/data.md)), at the profile each check names.

| File | Holds |
| --- | --- |
| [data.md](data.md) | DS-GM-27, the Assess archives, and DS-GM-28, the IMAP door; the `gmail-assess-` and `gmail-imap-` states |
| [cases.md](cases.md) | Bringing in and forgetting an archive, its picked-file classes, and its fixtures (GM-01); the size of the job (GM-02); IMAP and an app password (GM-26); own domain (GM-24) |

## Rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).


| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-GM-95 | Input shape | craft | Split fixtures use the R-GM-43 name with one stamp per export; one folder also holds another export's parts, and only same-stamp parts join | GM-01 | 2026-11-13 |
| R-GM-96 | Never sent or stored | safety | DS-GM-27's archive sits in a folder named with `DLPH-D27-CANARY-PATH-<n>`; after Forget, no file in the app home holds it | GM-01, GM-02 | 2026-11-13 |
| R-GM-99 | Never sent or stored | safety | After save, the app-password canary is in no plain-text file of the app home, besides R-GM-25's places | GM-26 | 2026-11-13 |
| R-GM-179 | Never sent or stored | safety | Each escaping entry in the path class targets a name holding `DLPH-D27-CANARY-ESCAPE-<n>`, so a run can search outside the app home for it | GM-01 | 2026-11-14 |
| R-GM-182 | Input shape | craft | The values of the 4 GiB boundary class are generated on demand, opt-in like `huge`, and never stored | GM-01 | 2026-11-14 |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-101 to D-GM-103).
