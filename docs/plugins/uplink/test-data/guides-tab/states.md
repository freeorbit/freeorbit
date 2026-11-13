# Guides tab: journey states

The states a scenario opens the app in. Dates are fixed (R-14).

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-guides-tab-ready` | `gmail-guide-assistant-ready` (Tomás, D17, D20 v1, rows A to E), with Claude as the model through the Claude stub and the key `fake-claude-key-DLPH-CANARY-SECRET-301`. The tool stub is connected with both tools allowed. Today is fixed at 2026-11-13. The Guides tab has never been opened, no cap has been set, and no run has happened. |
| `gmail-guides-tab-no-claude` | `gmail-guides-tab-ready`, with Claude not connected. |
| `gmail-guides-run-done` | `gmail-guides-tab-ready`, then the D22 script, run on 2026-11-13. Found and not checked: City Permits' Other emails and Delete account, Greenleaf's Other emails, row B's Change email and `Cerrar tarjeta \| "puntos"`. Lumen Ferry is left out. The next cap is $3.00. |
| `gmail-guides-stale` | `gmail-guides-tab-ready` on a catalog variant of v1 where First Harbor Bank's Change email is checked 2025-11-12 and Greenleaf's 2025-11-14. It also holds City Permits' Other emails as a found guide, checked by the user on 2025-11-10, with sources `DLPH-SOURCE-221` and `-222`. First Harbor Bank's Other emails is flagged with `DLPH-FLAG-1 Codes moved`. Today is fixed at 2026-11-13. |
| `gmail-guides-review-two-runs` | `gmail-guides-run-done`, with row B's two guides moved to a second run, dated 2026-11-14, with its own spend. Today is fixed at 2026-11-14. The manifest marks the added task's guide with a warning that its sources did not cover the task. |
| `gmail-guides-dev-build` | `gmail-guides-run-done` in a developer build. City Permits' Other emails and row B's Change email are marked checked. A temporary repo copy under `target/tmp` holds the catalog folder, with City Permits' v1 file and no file for row B. |
