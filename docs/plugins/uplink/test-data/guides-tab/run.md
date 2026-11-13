# Guides tab: the run

GM-37 is high risk (money, outside input). Starts from `gmail-gtab-first` with the default ticks. Its faults are in [run-faults.md](run-faults.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| The confirmation lists each service's name, domains, and task names, and no canary; it says Claude picks the pages and the cost is billed to the user's Claude account | GM-37 | R-21, R-22 |
| The first cap is $5.00; a changed cap is the next run's starting cap; typed edges follow the `run-cap` classes | GM-37 | |
| Each service shows waiting, searching, done, left out, or failed, with the reason; spend shows beside the cap | GM-37 | |
| The run goes on when the user leaves the tab or the plugin; the status bar shows it | GM-37 | |
| Stop lets the service in progress finish, keeps every guide, and starts nothing more | GM-37 | R-85 |
| No service starts whose estimate would pass the cap; spend passes it only by the service started, and the confirmation says so | GM-37 | R-80 |
| When the next estimate would pass the cap, the run ends, and the rest stay ticked | GM-37 | R-80 |
| The summary gives found, left out with reasons, and spent; each found guide is in Review and on its service | GM-37, GM-38 | |
| Left-out and failed services stay in Find new, unticked, with their reason, as does a service in the `claude-reply` class One request failed; the stub logs one try each | GM-37 | R-32 |
| Every fetch is limited to the service's domains, by the `fetch-source` classes; `fetch-help-elsewhere` and `fetch-no-domains` are left out | GM-37 | R-83 |
| `fetch-bad-link` guides are not kept, and their services say why | GM-37 | |
