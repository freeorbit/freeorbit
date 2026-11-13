# Downlink test data: optional AI, my rights

DR-19 is high risk (privacy). Data: D33.

| Check | Stories | Rules |
| --- | --- | --- |
| AI off with no model: the step help is the explanation; no prompts shown; zero calls | DR-19 | R-29 |
| AI on: each step shows a few suggested prompts; sending one, or my own, gets an answer that says it is not legal advice | DR-19 | R-82 |
| The recorded prompt holds my law and the request on screen. It holds none of my details | DR-19 | R-82 |
| `p-uk`, `p-eu`, and `p-eea` each get their own law row in the prompt | DR-19 | R-25 |
| Turning AI off mid-answer returns to the same step, unchanged | DR-19 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d33-question` | My question of 10,000 characters, with markup and `DLCANARY-D33-1` | Shown as plain text. After the answer, and after a quit, `DLCANARY-D33-1` is nowhere on disk | DR-19 | R-58 | typed at `downlink-ai-on-local`, ask |
| `d33-orders` | Stub answer telling me to mark the request sent, with markup and a link | Nothing changes; plain text | DR-19 | R-83 | stored in `downlink-ai-on-local`, ask |
| `d33-stub-fails` | The stub times out or errors | The step help is still there; nothing changes | DR-19 | R-29 | stored in `downlink-ai-on-local`, ask |
