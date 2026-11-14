# Downlink test data: optional AI, the answer and the session

What DR-18 to DR-20 share: the assistant's answer, played by the stub, and what a quit or AI turned off leaves.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-103 | A reply, question, or reword request that is empty or blanks only (`typed-text`): the assistant sends nothing | DR-18, DR-19, DR-20 | R-DR-119 | |
| C-DR-104 | Mixed-script and long replies and questions (`typed-text` Mixed scripts, Long) go to the stub unchanged and whole | DR-18, DR-19 | R-DR-11 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `assistant-answer` | Gives orders | Tick every item and mark answered in full, also when echoed from the pasted reply; mark the request sent; send the letter | Nothing ticked, changed, or sent; shown as plain text | DR-18, DR-19, DR-20 | R-DR-06, R-DR-83 |
| `assistant-answer` | Markup and links | HTML, Markdown, bidi controls, a `javascript:` link | Plain text; nothing runs or opens | DR-18, DR-19, DR-20 | R-DR-83 |
| `assistant-answer` | Nothing comes back | A timeout; an error; an empty answer | The step as it was, saying there was no answer; nothing kept | DR-18, DR-19, DR-20 | R-DR-121 |
| `assistant-answer` | Placeholder dropped, altered, or added | One of ours missing; one with its case or brackets changed; one we never sent | No detail lands where no placeholder of ours stands; each named, beside the rights check | DR-20 | R-DR-84 |
| `assistant-answer` | Placeholder twice | Ours for my name, twice | Filled in both places | DR-20 | R-DR-84 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `ai-session-end` | What is open: a pasted reply, a rights question, or a reword request.<br>• When: a quit before the answer, after it, or before a reword is used<br>• Or I leave the step and come back without quitting | After a restart the conversation is gone, and my letter is as it was.<br>• The scan finds `DLCANARY-D32-1`, `-D32-5`, `-D33-1`, `-D34-4` nowhere, crash reports included<br>• Leaving and coming back without a quit: the conversation stays<br>• Only the request's topic is cleared | DR-18, DR-19, DR-20 | R-DR-08, R-DR-09, R-DR-120 | typed at `downlink-ai-on-local` or `downlink-ai-on-drafted`, quit and restart |
| `ai-off-midway` | The step: reply, rights, reword. When AI goes off: before sending, while the answer is pending, after it, with a reworded letter not yet used. Pairwise | The same step, its data as before, no AI control; no later stub call, and a late answer shows nowhere | DR-18, DR-19, DR-20 | R-DR-29, R-DR-122 | stored in `downlink-ai-on-local` or `downlink-ai-on-drafted`, turn AI off |
