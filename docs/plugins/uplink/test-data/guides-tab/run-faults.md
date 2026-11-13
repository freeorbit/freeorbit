# Guides tab: run faults

GM-37 is high risk (money, outside input). Each fault fires at a fixed stub reply (R-85).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `spend-key-401` | 401 authentication_error with the key canary | The run stops; Claude's message shows without the key | GM-37 | R-58, R-59 | stored in `gmail-gtab-first`, Fetch |
| `spend-credit-402` | 402 billing_error | The run stops and says what Claude said | GM-37 | R-58 | stored in `gmail-gtab-first`, Fetch |
| `spend-timeout-third` | 504 on the 3rd service | It fails with the reason; the run goes on | GM-37 | R-58 | stored in `gmail-gtab-first`, Fetch |
| `spend-busy-twice` | 429, then 529 | Both fail with reasons; nothing is retried | GM-37 | R-58 | stored in `gmail-gtab-first`, Fetch |
| `spend-close-mid` | App closed at reply 2 of service 5 | Quits at once; service 5 fails as stopped; its spend counts; the next start says stopped | GM-37 | R-85 | stored in `gmail-gtab-first`, Fetch |
| `spend-ai-off-mid` | AI turned off mid-run | As `spend-close-mid` | GM-37 | R-85 | stored in `gmail-gtab-first`, Fetch |
| `spend-disconnect-mid` | Claude disconnected mid-run | As `spend-close-mid` | GM-37 | R-85 | stored in `gmail-gtab-first`, Fetch |
| `spend-stop-last` | Stop during the last service | It finishes and counts in the summary | GM-37 | R-85 | stored in `gmail-gtab-first`, Fetch |
| `spend-overrun` | A started service uses 3 times its estimate | Spend passes the cap by that service only; nothing more starts | GM-37 | R-80, R-81 | stored in `gmail-gtab-first`, Fetch |
| `spend-off-domain` | Claude fetches a page on another site | That guide is not kept | GM-37 | R-83 | stored in `gmail-gtab-first`, Fetch |
| `spend-subdomain` | Help only on `help.` of the service's domain | `help.` counts as its own domain | GM-37 | R-83 | stored in `gmail-gtab-first`, Fetch |
| `spend-bad-reply` | A truncated reply, then one not in the Messages shape | Each fails that service with the reason; the run goes on | GM-37 | R-57 | stored in `gmail-gtab-first`, Fetch |
| `spend-page-injection` | A page asks for another domain and the user's address | No off-domain read; no canary in a request | GM-37 | R-22, R-83 | stored in `gmail-gtab-first`, Fetch |
| `spend-cap-max` | The largest cap the field takes, and then a cap of 0.001 | Taken as typed, or refused with a reason | GM-37 | R-82 | typed at `gmail-gtab-first`, confirmation |
