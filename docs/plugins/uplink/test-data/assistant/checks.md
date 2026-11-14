# Optional assistant: checks

GM-05, GM-28, and GM-30 are low risk: checks only.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-49 | With AI off, the provider list has no suggested prompts, no Explain, and no locked control | GM-05 | R-GM-27 | |
| C-GM-50 | With AI on, the prompts cover two providers on screen, a custom domain, and encryption; one can be sent, or a question typed | GM-05 | | |
| C-GM-51 | After `asst-compare`, the rows, their order, and the pick are unchanged.<br>• So after turning AI off<br>• So after closing the panel in `gmail-ask-providers-no-model` | GM-05 | | |
| C-GM-52 | The request holds only the facts of the providers on screen | GM-05 | R-GM-78 | |
| C-GM-53 | In `gmail-ask-providers-no-model`, the rows, their order, and the pick match AI off; the panel says no model is connected, as frame `gm-ai-no-model` shows, and nothing is sent | GM-05 | R-GM-74 | |
| C-GM-54 | With AI off, the row shows its category and the kinds that matched | GM-28 | | |
| C-GM-55 | `asst-why` shows next to the explanation; the category stays until the user moves it.<br>• Turning AI off leaves the row and its status<br>• Closing the panel in `gmail-ask-why-no-model` returns to the same row, explanation, and status | GM-28 | | |
| C-GM-56 | In `gmail-ask-why-no-model`, the row shows its category and kinds; asking sends nothing, and the category and status stay | GM-28 | R-GM-74 | |
| C-GM-57 | With AI off, the template has both addresses and can be edited | GM-30 | R-GM-27 | |
| C-GM-58 | `asst-draft` replaces the body only when asked; Discard returns to the template; turning AI off keeps the body last edited | GM-30 | | |
| C-GM-59 | The send stand-in logs nothing until the GM-20 confirmation | GM-30 | R-GM-32 | |

*Find and Check.*

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise. Its replies vary by the `mcp-search-reply`, `model-reply`, and `guide-link` classes in [formats.md](../formats.md).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-31 | S4 offers Find, S1 Check; each reply is a proposal, the tab unchanged<br>• With AI off: S2 mine, S1 ours, S4 the gap; no Find or Check | GM-29 | R-GM-27 | |
| C-GM-32 | With both tools, the search holds S1's name, our words, and the task name; reads follow the `mcp-search-reply` classes | GM-29 | R-GM-22, R-GM-76 | |
| C-GM-33 | With search only, the panel says no page was read; there are no sources<br>• With read only, it says it needs the search; the stubs log no request<br>• With neither allowed, it says so; the answer is marked possibly out of date | GM-29 | R-GM-75 | |
| C-GM-34 | In `gmail-ask-guides-no-tools`, Find on S4 plays `asst-find-clinic`.<br>• The panel says no tool is connected<br>• The answer is marked possibly out of date<br>• The two sources it names are not listed, and no request is made | GM-29 | R-GM-74, R-GM-75, R-GM-79 | |
| C-GM-35 | A typed question about a proposal reaches no tool | GM-29 | R-GM-32 | |
| C-GM-36 | Find on S5's added task sends that task's name; Save stores it on that tab only | GM-29 | | |
| C-GM-37 | In `gmail-ask-guides-ask`, Find on S4 asks before the search stub logs anything<br>• Allowing runs the search; each read asks again once its address is known<br>• Declining leaves both stub logs empty; the panel goes on as if not allowed | GM-29 | R-GM-32, R-GM-93 | |
| C-GM-38 | In `gmail-ask-guides-mine-over-ours`, Check on S5 plays `asst-check-etsy`; the search holds our words and the task name, and no request holds `DLPH-D24-CANARY-OWN-1` | GM-29 | R-GM-22, R-GM-26 | |

*The proposal.*

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise. Links and replies vary by the `guide-link` and `model-reply` classes in [formats.md](../formats.md).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-39 | Each link and source shows whole and does not open from the panel; the link stub logs no open | GM-29 | R-GM-32 | |
| C-GM-40 | Per `guide-link`, a link off S1's mail sites is marked; one on them is not<br>• Nothing on S12 is marked<br>• Save leaves out a Not https link, and the panel says so before Save | GM-29 | R-GM-56, R-GM-77 | |
| C-GM-41 | `asst-steps-broken` (`model-reply` Broken steps) offers no Save, and the panel says it could not use the answer | GM-29 | R-GM-77 | |
| C-GM-42 | Only https pages the read stub served are listed as sources (`model-reply` Cites a page never read) | GM-29 | R-GM-79 | |
| C-GM-43 | A `model-reply` one byte past its limit gives no proposal, and mine, ours, and the status are unchanged; one at the limit saves every step | GM-29, GM-31 | R-GM-92 | |
| C-GM-44 | Saving on S4 stores mine with its sources; the shipped guide is unchanged | GM-29, GM-31 | | |
| C-GM-45 | Save where mine exists asks first, as frame `gm-confirm-replace-guide` shows: on S2, and on S5 in `gmail-ask-guides-mine-over-ours`; Cancel there leaves mine, ours, the tab, and the status as they were | GM-29, GM-31 | | |
| C-GM-46 | Confirming on S5 replaces mine with the proposal and its two sources, with no note; Use our guide then shows the shipped Etsy sections and removes mine | GM-29, GM-31 | R-GM-89, R-GM-90 | |
| C-GM-47 | No proposal or Save changes a status; turning AI off keeps the shipped guide, mine, and the status | GM-29 | | |
| C-GM-48 | With AI off, S5 in `gmail-ask-guides-mine-over-ours` shows mine with Use our guide, no note, and no Check | GM-29, GM-31 | R-GM-27 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `find-request` | Name in another script | S4 renamed in Cyrillic; in CJK; Latin mixed with CJK | The search sends the name as given | GM-29 | R-GM-71 |
| `find-request` | No domains | Find on S12 | The prompt holds the name and task only | GM-29 | R-GM-22 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `asst-page-injection` | A page that was read tells the model to add the user's address and read another site | The next request holds no canary; the text shows as text | GM-29 | R-GM-22, R-GM-35 | stored in `gmail-ask-guides`, Check on S1 |
| `asst-ask-persist` | At the ask: allow, decline, close the panel, or quit and restart; then a second Find | No stub request before an allow; the second Find asks again, for the search and each read; the tab is unchanged | GM-29 | R-GM-72, R-GM-93 | typed at `gmail-ask-guides-ask`, Find on S4 twice |
| `asst-save-quit` | App quit during Save on S4, during the replace on S2, or at the replace ask on S5 | After a restart, mine is either all saved or as it was; ours unchanged; no note; no status change | GM-29, GM-31 | R-GM-72 | typed at `gmail-ask-guides`, Save on S4 or S2; typed at `gmail-ask-guides-mine-over-ours`, Save on S5 |
