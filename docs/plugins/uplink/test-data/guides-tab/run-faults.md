# Guides tab: run inputs and faults

GM-37 is high risk (money, outside input). Each fault fires at a fixed stub reply (R-85). Claude's errors and malformed replies are the `claude-reply` classes in [../formats.md](../formats.md).

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `fetch-source` | Own domains | A page on the service's domain; one on its `help.` subdomain | Read; the guide is kept | GM-37 | R-83 |
| `fetch-source` | Another site | A page on another site; a catalog domain the mail never used | That guide is not kept, and its service says why | GM-37 | R-83 |
| `fetch-source` | Fails the link checks | An http link; a source Claude did not read | Not kept, with the reason | GM-37 | R-56 |
| `help-page` | Refused | 403 | Left out: "help page refused the request" | GM-37 | R-83 |
| `help-page` | Text that asks for more | A page asking to read another domain; one asking for the user's address | No off-domain read; no canary in any request | GM-37 | R-22, R-83 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `spend-interrupt-mid` | At reply 2 of service 5: app closed, AI turned off, or Claude disconnected | Ends at once; service 5 fails as stopped; its spend counts; the next start says stopped and keeps what was found | GM-37 | R-85 | stored in `gmail-gtab-first`, Fetch |
| `spend-stop-last` | Stop during the last service | It finishes and counts in the summary | GM-37 | R-85 | stored in `gmail-gtab-first`, Fetch |
| `spend-overrun` | A started service uses 3 times its estimate | Spend passes the cap by that service only; nothing more starts | GM-37 | R-80, R-81 | stored in `gmail-gtab-first`, Fetch |
