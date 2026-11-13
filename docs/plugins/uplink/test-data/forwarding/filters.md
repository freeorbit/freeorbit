# Forwarding and filters: filters and labels

GM-12 has no Risk line, so it gets checks only.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-filters-listed` shows L1 to L8 and every D23 `tiny` user label | GM-12 | R-134 |
| Each filter row shows its criteria and its action, L3's delete and L6's forward included | GM-12 | |
| `Money/Bank` and `Receipts ✓` show whole, in their own script | GM-12 | R-47 |
| Nothing is recreated: neither the Gmail-side stand-in nor D39 logs a command | GM-12 | R-33, R-133 |
| Recreate myself and ignore are saved; `gmail-filters-marked` is the same after a restart | GM-12 | R-136 |
| `gmail-filters-none` lists the labels and says no filter export was found | GM-12 | R-63 |
| `small` and `typical` list each filter and label in the manifest once | GM-12 | R-38 |
| L2's canary is in no log, outgoing request, or export | GM-12 | R-135, R-23 |
| Help says nothing is recreated for the user, and what each mark means | GM-12 | |
| Every state finishes with AI off and no model | GM-12 | R-27 |
