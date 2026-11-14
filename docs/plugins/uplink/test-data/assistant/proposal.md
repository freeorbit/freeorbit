# Optional assistant: the proposal

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise. Links and replies vary by the `guide-link` and `model-reply` classes in [formats.md](../formats.md).

## Checks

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

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `asst-save-quit` | App quit during Save on S4, during the replace on S2, or at the replace ask on S5 | After a restart, mine is either all saved or as it was; ours unchanged; no note; no status change | GM-29, GM-31 | R-GM-72 | typed at `gmail-ask-guides`, Save on S4 or S2; typed at `gmail-ask-guides-mine-over-ours`, Save on S5 |
