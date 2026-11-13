# Guides tab: the expected list and the script

Part of [D22](data.md): what Find new lists on first open, and the steps every topic's checks follow.

**Expected listing in Find new.** The manifest has one row for every D17 `.test` service. These follow from D20 v1 and GM-36:

| Service | Category | Listed for | Why |
| --- | --- | --- | --- |
| First Harbor Bank | Finance | Not listed | Ours covers Change email and Other emails |
| City Permits | Government | Other emails | Ours covers Change email only |
| Greenleaf | Health | Other emails | Ours covers Change email only |
| Harbor Weekly | Newsletters | Not listed | Newsletters need no fetch |
| Lumen Ferry (row E) | Unsorted | Change email, last in Unsorted | Added by name, no domains |
| Row C | | Not for the task with its own sections | Its own guide covers it |
| Row D | | Not for the task with its note | Its own note covers it |
| Rows done, skipped, or delete account instead | | Listed, unticked, with the reason | GM-36 |

**Script.** From `gmail-guides-tab-ready`, today and the run date fixed at 2026-11-13:

1. Open Accounts, read the no-guide line, press Find guides.
2. Read the three views and their counts.
3. Add Delete account on City Permits. On row B, add the task `Cerrar tarjeta | "puntos"` (GM-31) and tick it.
4. Untick and re-tick Greenleaf, leave, restart, return.
5. Fetch, read the confirmation, Cancel. Fetch again, set the cap to $3.00, confirm.
6. While it runs, go to the checklist, then another plugin, and back.
7. Read the summary. Open City Permits' Other emails and Delete account, Greenleaf's Other emails, and row B's Change email and added task.

The stub finds and passes every ticked service's guides, except Lumen Ferry, left out for having no domains.
