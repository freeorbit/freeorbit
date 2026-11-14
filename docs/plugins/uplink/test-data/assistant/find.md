# Optional assistant: Find and Check

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise. Its replies vary by the `mcp-search-reply`, `model-reply`, `claude-reply`, and `guide-link` classes in [formats.md](../formats.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| S4 offers Find, S1 Check; each reply is a proposal, the tab unchanged<br>• With AI off: S2 mine, S1 ours, S4 the gap; no Find or Check | GM-29 | R-27 |
| With both tools, the search holds S1's name, our words, and the task name; reads follow the `mcp-search-reply` classes | GM-29 | R-22, R-76 |
| With search only, the panel says no page was read; there are no sources<br>• With read only, it says it needs the search; the stubs log no request<br>• With neither allowed, it says so; the answer is marked possibly out of date | GM-29 | R-75 |
| In `gmail-ask-guides-no-tools`, Find on S4 plays `asst-find-clinic`.<br>• The panel says no tool is connected<br>• The answer is marked possibly out of date<br>• The two sources it names are not listed, and no request is made | GM-29 | R-74, R-75, R-79 |
| A typed question about a proposal reaches no tool | GM-29 | R-32 |
| Find on S5's added task sends that task's name; Save stores it on that tab only | GM-29 | |
| In `gmail-ask-claude`, the MCP stubs get nothing, and the panel says Claude chose.<br>• The sources are every page the stub fetched (`claude-reply` Fetches past 3 pages)<br>• A fetch off the service's domains drops the guide<br>• `claude-reply` Account refused shows Claude's message in the panel, without the key | GM-29, GM-37 | R-57, R-58, R-59, R-83 |
| In `gmail-ask-guides-ask`, Find on S4 asks before the search stub logs anything<br>• Allowing runs the search; each read asks again once its address is known<br>• Declining leaves both stub logs empty; the panel goes on as if not allowed | GM-29 | R-32, R-93 |
| In `gmail-ask-guides-mine-over-ours`, Check on S5 plays `asst-check-etsy`; the search holds our words and the task name, and no request holds `DLPH-D24-CANARY-OWN-1` | GM-29 | R-22, R-26 |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `find-request` | Name in another script | S4 renamed in Cyrillic; in CJK; Latin mixed with CJK | The search sends the name as given | GM-29 | R-71 |
| `find-request` | No domains | Find on S12 | The prompt holds the name and task only | GM-29 | R-22 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `asst-page-injection` | A page that was read tells the model to add the user's address and read another site | The next request holds no canary; the text shows as text | GM-29 | R-22, R-35 | stored in `gmail-ask-guides`, Check on S1 |
| `asst-ask-persist` | At the ask: allow, decline, close the panel, or quit and restart; then a second Find | No stub request before an allow; the second Find asks again, for the search and each read; the tab is unchanged | GM-29 | R-72, R-93 | typed at `gmail-ask-guides-ask`, Find on S4 twice |
