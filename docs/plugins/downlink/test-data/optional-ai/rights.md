# Downlink test data: optional AI, my rights

DR-19 is high risk (privacy). Data: D33. The question is `typed-text` ([formats.md](../formats.md#input-classes)); the answer's classes are in [session.md](session.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-97 | AI off with no model: the step help is the explanation; no prompts shown; zero calls | DR-19 | R-29 | |
| C-98 | AI on: each step shows a few suggested prompts; sending one, or my own, gets an answer that says it is not legal advice | DR-19 | R-82 | |
| C-99 | The recorded prompt holds my law and the request on screen, and none of `DLCANARY-D33-2` to `-5` or `DLCANARY-SH-11` to `-15` | DR-19 | R-82, R-124 | |
| C-100 | After the answer, `DLCANARY-D33-1` is nowhere on disk | DR-19 | R-08 | |
| C-101 | A question in each `typed-text` class: a blank one sends nothing; the rest go as typed and show as plain text | DR-19 | R-58, R-119 | |
| C-102 | `ai-off-midway` leaves the step unchanged | DR-19 | R-29, R-122 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `rights-question` | Holds my details | My name, account, and reference typed into the question, carrying `DLCANARY-D33-2` to `-4` | They go as Reword's placeholders (masked); the prompt holds none of the canaries | DR-19 | R-124 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d33-steps` | The step and persona: `downlink-lives-no` at Pick companies, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-ai-on-local-form-acked`, and `downlink-lives-ch`, each with AI on | Each persona's own law row, and only the request on screen, or none.<br>• `p-eea`: the NO row; `p-eu`: GDPR with `DE-BY`; `p-uk`: UK GDPR<br>• `p-out`: the answer names no law, and the request is kept by hand | DR-19 | R-25, R-82 | stored in each state, ask |
