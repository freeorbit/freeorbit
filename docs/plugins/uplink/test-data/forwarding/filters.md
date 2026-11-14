# Forwarding and filters: filters and labels

GM-12 has no Risk line, so it gets checks only.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-89 | `gmail-filters-listed` shows L1 to L8 and every DS-GM-23 `tiny` user label | GM-12 | R-GM-134 | |
| C-GM-90 | Each filter row shows its criteria and its action, L3's delete and L6's forward included | GM-12 | | |
| C-GM-91 | `Money/Bank` and `Receipts ✓` show whole, in their own script | GM-12 | R-GM-47 | |
| C-GM-92 | Nothing is recreated: neither the Gmail-side stand-in nor DS-GM-39 logs a command | GM-12 | R-GM-33, R-GM-133 | |
| C-GM-93 | Recreate myself and ignore are saved; `gmail-filters-marked` is the same after a restart | GM-12 | R-GM-136 | |
| C-GM-94 | `gmail-filters-none` lists the labels and says no filter export was found | GM-12 | R-GM-63 | |
| C-GM-95 | `small` and `typical` list each filter and label in the manifest once | GM-12 | R-GM-38 | |
| C-GM-96 | L2's canary is in no log, outgoing request, or export | GM-12 | R-GM-135, R-GM-23 | |
| C-GM-97 | Help says nothing is recreated for the user, and what each mark means | GM-12 | | walk |
