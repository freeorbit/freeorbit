# uplink decisions, closed

Decisions in uplink that a later one replaced, with what replaced them. Cite one by its ID.

| ID | Date | Decision | Why | Status |
| --- | --- | --- | --- | --- |
| D-GM-183 | 2026-11-24 | 39e times Tell at 1,000 made-up contacts seeded by SQL, not 5,000: at 5,000 the dev app's Tell tab passes the test app's 1.5 GB memory cap. | Ken dropped the 5,000 timing, 2026-11-24; the fixes stand. | superseded by D-GM-184 |
| D-GM-181 | 2026-11-24 | 39e times Tell at 5,000 made-up contacts seeded by SQL into a throwaway app, as time_the_tell_state does, with no new test-data profile. | A one-off timing rig needs no spec, generator, or rule change (Ken, 2026-11-24). | superseded by D-GM-183 |
| D-GM-093 | 2026-11-13 | Mailbox size is messages and bytes, Spam, Trash, and Drafts included; a missing part is brought first, and the summary names the parts read; no Mail folder gives zero mail. | Ken accepted the 38d test-data draft's answers, 2026-11-13. | superseded by D-GM-155 |
| D-GM-056 | 2026-11-04 | Publishing is a hand-started publish.yml with a tag input; staging adds a fixed footer with the supported systems and, until the host exists, that it does not self-update. | Pressing Run stays the approval for every release step. | moved to D-ST-087 |
| D-GM-054 | 2026-11-03 | Chunk 22. A draft guide stays outside `data/services/` until `accept`, so only reviewed guides ship. Commands are built first, and the TUI follows one real batch of 5 services. | A wrong step cannot reach users through a missed review, and a real batch may change the flow the TUI would sit on. | superseded by D-GM-064 |
| D-GM-049 | 2026-11-02 | Work repeated a third time becomes a small script that reads the repo's shape, needs no new dependency, and reports facts. | One session hand-wrote about 45 check commands and 42 ledger edits, and one edit misplaced 22 findings. | moved to D-WF-089 |
| D-GM-048 | 2026-11-02 | Structure review gets a scan for what a model should not recount, an end-to-end walk of a feature, and new CS- rules and TEST-, ERR-, and UI- prefixes. | Half of 51 structure findings were stretched to fit two rules, and the method was one sentence. | moved to D-WF-090 |
| D-GM-047 | 2026-11-02 | Security review starts from the threat model's trust boundaries, and the rubric gains SEC-TRUST, SEC-INJECT, SEC-CLAIM, SEC-STORE, and SEC-SUPPLY. | 18 of 22 SEC findings sat under two rules, so the review found mostly what its rules named. | moved to D-WF-091 |
| D-GM-046 | 2026-11-02 | Types and constants are grouped by feature (CS-TYPES), data that grows is found automatically (CS-LIST), and Uplink's catalog is split into mod, types, and file. | A folder of enums parts them from their code, and a new guide should be one new file. | moved to D-WF-092 |
| D-GM-044 | 2026-11-02 | The catalog tool's model finds and cites public help pages by web search in a Claude Code session; a guide refreshes by age, a changed source, or a flag. | No API key or per-run billing, and a fresh session per batch keeps searched pages from piling up. | superseded by D-GM-065 |
