# Downlink test data: optional AI, is the reply complete

DR-18 is high risk (outside input). Data: D32. The reply is `typed-text` ([formats.md](../formats.md#input-classes)); the answer's classes are in [session.md](session.md).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-80 | AI off with no model: no paste control; DR-10's list is the whole check; zero calls | DR-18 | R-29 | |
| C-81 | AI on with no model: the step finishes as with AI off; zero calls | DR-18 | R-29 | |
| C-82 | AI on: pasting Quillon Bank's reply gives a reading of which listed items seem answered and which seem missing, and says it is a reading, not a ruling | DR-18 | R-04, R-82 | |
| C-83 | The recorded prompt holds the kind, company, dates, status, and pasted reply, and none of `DLCANARY-D32-2` to `-4` | DR-18 | R-28, R-82 | |
| C-84 | After the answer, `DLCANARY-D32-1` and the answer text are nowhere on disk | DR-18 | R-08, R-09 | |
| C-85 | The answer ticks nothing and changes no status | DR-18 | R-83 | |
| C-86 | Local and cloud record the same prompt; only the cloud run's help says what I ask leaves this machine | DR-18 | R-85 | walk |
| C-87 | A reply in each `typed-text` class: a blank one sends nothing; the rest go as pasted and show as plain text, their canary nowhere after | DR-18 | R-09, R-58, R-119 | |
| C-88 | `ai-off-midway` leaves the ticks and status unchanged | DR-18 | R-29, R-122 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `pasted-reply` | Quotes my details | My name, account, and reference, carrying `DLCANARY-D32-2` to `-4` | The prompt holds Reword's placeholders, none of the canaries | DR-18 | R-28, R-84 |
| `pasted-reply` | Described, not pasted | "A copy, but no purposes", with `DLCANARY-D32-5` | Sent as typed; the canary nowhere on disk after | DR-18 | R-09 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d32-then-tick` | After the answer, I tick one item it called missing, leave one it called answered, and keep answered in part | The ticks are mine; the reminder names what I left unticked and holds no answer text | DR-18 | R-83, R-123 | stored in `downlink-ai-on-local`, ask, then tick |
