# Choose a provider and Set up: rules

The shared rules are in [core.md](../core.md) and [formats.md](../formats.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-GM-110 | Shipping | App runs read the shipped provider list without writing to it; fixture lists v1 and v2 serve unit runs only, and v2 adds one `.test` provider | GM-03, GM-04 | 2026-11-13 |
| R-GM-111 | Money and limits | Price checks assert that the cell names the free tier, or that there is none, and any paid need for a domain or encryption, never an amount | GM-03 | 2026-11-13 |
| R-GM-112 | Time | The snapshot date shown is the list's own date, never the fixed today or the clock | GM-03 | 2026-11-13 |
| R-GM-113 | State | The list's order is the list's own, the same for every persona, setting, and restart | GM-03, GM-04 | 2026-11-13 |
| R-GM-114 | Stand-ins | Every provider link, on the list or in a setup guide, opens the link stand-in (R-GM-91), which logs it and opens nothing | GM-03, GM-06 | 2026-11-13 |
| R-GM-115 | Stand-ins | Typing, checking, and accepting the new address makes no request: every stand-in log stays empty across it | GM-06, GM-24 | 2026-11-13 |
| R-GM-158 | Input shape | Address lengths follow RFC 5321 §4.5.3.1: a 64-octet local part, 255-octet domain, and 256-octet path, so 254 octets in all; the `new-address` classes sit at each limit and one past | GM-06 | 2026-11-14 |
| R-GM-233 | Shipping | A dropped pick is a stored pick of a `.test` provider no list ships.<br>• In unit runs, by fixture list v3, which is v2 without P4<br>• The shipped list is never edited for it | GM-04 | 2026-11-14 |
| R-GM-234 | Shipping | The build check reads five one-gap lists, each v1 with one of the five facts blank; each fails, naming the provider and the fact | GM-03 | 2026-11-14 |
