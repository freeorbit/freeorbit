# Forwarding and filters: rules

The shared rules are in [core.md](../core.md), [formats.md](../formats.md), and [shared/rules.md](../shared/rules.md).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-GM-134 | Input shape | DS-GM-35's filter export follows Gmail's Export on Filters (Google's "Create rules to filter your emails")<br>• it uses every criterion and action Ken's shape check finds<br>• and never guesses a property name (R-GM-47, R-GM-63) | GM-12 | 2026-11-13 |
| R-GM-135 | Never sent or stored | Filter criteria, a filter's forward-to address, and label names carry `DLPH-D35-CANARY-FILTER-<n>`; none reaches a request, a log, or an export | GM-12 | 2026-11-13 |
| R-GM-136 | State | The forwarding mark, the keep-a-copy choice, and each filter and label mark are checked again after a restart in the same app home | GM-11, GM-12 | 2026-11-13 |
| R-GM-137 | Stand-ins | Google's forwarding confirmation is planted in DS-GM-39's INBOX, from `forwarding-noreply@google.com`, with a fake code `DLPH-D35-CODE-<n>` and a link to `.invalid` | GM-11 | 2026-11-13 |
