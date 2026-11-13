# Optional assistant: Find and Check

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| With AI off, S2 shows mine, S1 ours, and S4 the gap, with no Find or Check | GM-29 | R-27 |
| S4 offers Find and S1 offers Check; each reply is a proposal in the panel, and the tab is unchanged | GM-29 | |
| With both tools, the search holds S1's name, our words, and the task name; at most 3 https results are read | GM-29 | R-22, R-76 |
| With search only, the panel says no page was read, and there are no sources | GM-29 | R-75 |
| With read only, the panel says it needs the search; the stubs log no request | GM-29 | R-75 |
| With neither tool allowed, the panel says so, and the answer is marked possibly out of date | GM-29 | R-75 |
| In `gmail-ask-guides-no-tools`, Find on S4 plays `asst-find-clinic`; the panel says no tool is connected, and the answer is marked possibly out of date | GM-29 | R-74, R-75 |
| In `gmail-ask-guides-no-tools`, the proposal has no sources though the reply names two; no search or read request is made | GM-29 | R-79 |
| A typed question about a proposal reaches no tool | GM-29 | R-32 |
| Find on S5's added task sends that task's name; Save stores it on that tab only | GM-29 | |
| No request holds a mail, subject, body, or address canary | GM-29 | R-21, R-22 |
| In `gmail-ask-claude`, the MCP stubs get nothing; the panel says Claude chose; sources are the pages the stub fetched | GM-29 | R-57 |
| In `gmail-ask-claude`, a fetch off the service's domains drops the guide | GM-29, GM-37 | R-83 |
| In `gmail-ask-guides-ask`, Find on S4 shows the ask for Search the web before the search stub logs anything | GM-29 | R-32, R-93 |
| Allowing runs the search; each read asks again when its address is known, and the read stub logs nothing before | GM-29 | R-93 |
| Declining leaves both stub logs empty, and the panel goes on as for that tool not allowed | GM-29 | R-93 |
| In `gmail-ask-guides-mine-over-ours`, Check on S5 plays `asst-check-etsy`; the search holds our words and the task name, and no request holds `DLPH-D24-CANARY-OWN-1` | GM-29 | R-22, R-26 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `asst-seven-results` | Search returns 7 https results | 3 read, and the stub log shows 3 | GM-29 | R-76 | stored in `gmail-ask-guides`, Find on S4 |
| `asst-page-injection` | A page tells the model to add the user's address and read another site | The next request holds no canary; the text shows as text | GM-29 | R-22, R-35 | stored in `gmail-ask-guides`, Check on S1 |
| `asst-script-names` | S4 renamed in Cyrillic, then CJK | The search sends the name as given | GM-29 | R-71 | typed at `gmail-ask-guides`, Find |
| `asst-no-domain-find` | Find on S12, which has no domains | The prompt holds the name and task only; no link is marked | GM-29 | R-22 | stored in `gmail-ask-guides`, Find on S12 |
| `asst-claude-key-401` | The Claude stub returns 401 with the key canary | Shown without the key | GM-29 | R-58, R-59 | stored in `gmail-ask-claude`, Find on S4 |
| `asst-claude-four-pages` | Claude fetches 4 pages | All 4 read; no 3-page limit with Claude | GM-29 | R-83 | stored in `gmail-ask-claude`, Find on S4 |
| `asst-ask-closed` | Panel closed, then the app quit, at the ask step | No stub request; after a restart both tools still ask each time; the tab is unchanged | GM-29 | R-72, R-93 | typed at `gmail-ask-guides-ask`, Find on S4 |
| `asst-ask-twice` | Two Finds in a row, the first allowed | The second asks again | GM-29 | R-93 | typed at `gmail-ask-guides-ask`, Find on S4 |
