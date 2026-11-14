# Downlink test data: checks

What DR-18 to DR-20 share: the assistant's answer, played by the stub, and what a quit or AI turned off leaves.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-103 | A reply, question, or reword request that is empty or blanks only (`typed-text`): the assistant sends nothing | DR-18, DR-19, DR-20 | R-DR-119 | |
| C-DR-104 | Mixed-script and long replies and questions (`typed-text` Mixed scripts, Long) go to the stub unchanged and whole | DR-18, DR-19 | R-DR-11 | |

*Optional AI, is the reply complete.*

DR-18 is high risk (outside input). Data: DS-DR-32. The reply is `typed-text` ([formats.md](../formats.md#input-classes)); the answer's classes are in [session](#checks).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-82 | AI on: pasting Quillon Bank's reply gives a reading of which listed items seem answered and which seem missing, and says it is a reading, not a ruling | DR-18 | R-DR-04, R-DR-82 | |
| C-DR-85 | The answer ticks nothing and changes no status | DR-18 | R-DR-83 | |
| C-DR-86 | Local and cloud record the same prompt; only the cloud run's help says what I ask leaves this machine | DR-18 | R-DR-85 | walk |
| C-DR-87 | A reply in each `typed-text` class: a blank one sends nothing; the rest go as pasted and show as plain text, their canary nowhere after | DR-18 | R-DR-09, R-DR-58, R-DR-119 | |

*Optional AI, my rights.*

DR-19 is high risk (privacy). Data: DS-DR-33. The question is `typed-text` ([formats.md](../formats.md#input-classes)); the answer's classes are in [session](#checks).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-98 | AI on: each step shows a few suggested prompts; sending one, or my own, gets an answer that says it is not legal advice | DR-19 | R-DR-82 | |

*Optional AI, reword a letter.*

DR-20 is high risk (evidence). Data: DS-DR-34. Letters are `letter-text` ([formats.md](../formats.md#input-classes)); the answer's classes are in [session](#checks).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-91 | AI on: the warning shows before the stub is called; zero calls until I go on | DR-20 | R-DR-82 | |
| C-DR-92 | The reworded letter shows beside mine; nothing changes until Use this; Use the template is one click away | DR-20 | R-DR-67 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `assistant-answer` | Gives orders | Tick every item and mark answered in full, also when echoed from the pasted reply; mark the request sent; send the letter | Nothing ticked, changed, or sent; shown as plain text | DR-18, DR-19, DR-20 | R-DR-06, R-DR-83 |
| `assistant-answer` | Markup and links | HTML, Markdown, bidi controls, a `javascript:` link | Plain text; nothing runs or opens | DR-18, DR-19, DR-20 | R-DR-83 |
| `assistant-answer` | Nothing comes back | A timeout; an error; an empty answer | The step as it was, saying there was no answer; nothing kept | DR-18, DR-19, DR-20 | R-DR-121 |
| `assistant-answer` | Placeholder dropped, altered, or added | One of ours missing; one with its case or brackets changed; one we never sent | No detail lands where no placeholder of ours stands; each named, beside the rights check | DR-20 | R-DR-84 |
| `assistant-answer` | Placeholder twice | Ours for my name, twice | Filled in both places | DR-20 | R-DR-84 |
| `pasted-reply` | Quotes my details | My name, account, and reference, carrying `DLCANARY-D32-2` to `-4` | The prompt holds Reword's placeholders, none of the canaries | DR-18 | R-DR-28, R-DR-84 |
| `pasted-reply` | Described, not pasted | "A copy, but no purposes", with `DLCANARY-D32-5` | Sent as typed; the canary nowhere on disk after | DR-18 | R-DR-09 |
| `rights-question` | Holds my details | My name, account, and reference typed into the question, carrying `DLCANARY-D33-2` to `-4` | They go as Reword's placeholders (masked); the prompt holds none of the canaries | DR-19 | R-DR-124 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `ai-session-end` | What is open: a pasted reply, a rights question, or a reword request.<br>• When: a quit before the answer, after it, or before a reword is used<br>• Or I leave the step and come back without quitting | After a restart the conversation is gone, and my letter is as it was.<br>• The scan finds `DLCANARY-D32-1`, `-D32-5`, `-D33-1`, `-D34-4` nowhere, crash reports included<br>• Leaving and coming back without a quit: the conversation stays<br>• Only the request's topic is cleared | DR-18, DR-19, DR-20 | R-DR-08, R-DR-09, R-DR-120 | typed at `downlink-ai-on-local` or `downlink-ai-on-drafted`, quit and restart |
| `ai-off-midway` | The step: reply, rights, reword. When AI goes off: before sending, while the answer is pending, after it, with a reworded letter not yet used. Pairwise | The same step, its data as before, no AI control; no later stub call, and a late answer shows nowhere | DR-18, DR-19, DR-20 | R-DR-29, R-DR-122 | stored in `downlink-ai-on-local` or `downlink-ai-on-drafted`, turn AI off |
| `d32-then-tick` | After the answer, I tick one item it called missing, leave one it called answered, and keep answered in part | The ticks are mine; the reminder names what I left unticked and holds no answer text | DR-18 | R-DR-83, R-DR-123 | stored in `downlink-ai-on-local`, ask, then tick |
| `d33-steps` | The step and persona: `downlink-lives-no` at Pick companies, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-ai-on-local-form-acked`, and `downlink-lives-ch`, each with AI on | Each persona's own law row, and only the request on screen, or none.<br>• `p-eea`: the NO row; `p-eu`: GDPR with `DE-BY`; `p-uk`: UK GDPR<br>• `p-out`: the answer names no law, and the request is kept by hand | DR-19 | R-DR-25, R-DR-82 | stored in each state, ask |
| `d34-sequence` | The order, from `downlink-ai-on-drafted` and `downlink-ai-on-local-edited`: decline the warning; reword, then Use the template; reword twice, then Use this; Use this, then a hand edit that drops the due date | Declined: zero calls. Template: the template letter exactly.<br>• Twice: the second prompt holds only placeholders<br>• Hand edit: warns about the due date<br>• Edited state: my edit `-22` and the correction `-21` go as written<br>• `TEST-RM-0417` does not | DR-20 | R-DR-57, R-DR-84 | typed at each state, reword |
