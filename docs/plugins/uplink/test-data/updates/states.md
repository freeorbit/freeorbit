# Guided account updates: states

Each starts from an empty app home with DS-GM-23 `tiny`, Mara, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-updates-fresh` | Scanned with catalog v1. S12 added by name. Every service is to do. Help strip shown. No service opened |
| `gmail-updates-midway` | From fresh: S2 and S5 done, S6 skipped, S10 delete account instead, S7 unsubscribe. Newsletters group collapsed. No filter |
| `gmail-updates-own-guides` | From midway, own guides on four services.<br>• S2 Change email: own sections, two link buttons, two sources from a saved proposal<br>• S4 Unsubscribe and S11 Change email: own notes<br>• S5: added task "Close loyalty card", with sections |
| `gmail-updates-catalog-v2` | From `gmail-updates-own-guides`, updated to catalog v2.<br>• S2 Change email shows "our guide was updated"<br>• S1 Change email: own sections saved over our 2025-01-01 guide<br>• One step differs, so the app shows "Our guide was updated" (R-GM-89, R-GM-90) |
| `gmail-updates-downlink-on` | Midway, with Downlink installed and on. Nothing sent yet |
| `gmail-updates-downlink-sent` | From downlink-on: S1, S2, and S3 sent once |
| `gmail-updates-typical` | DS-GM-23 `typical`, 180 services, 60 handled across all statuses, two groups collapsed |

## In the app

The app reads the shipped catalog (R-GM-89), so only real-domain services show our guide there; `.test` services show "no guide yet". Checks on a `.test` guide or on v2 run on the fixture catalog. The states need these shipped guides, and the build fails without them (R-GM-90).

| Service | Needs in the shipped catalog | For |
| --- | --- | --- |
| S1 Netflix | Change email with steps; missing today, so the build lists it as its one known gap (Ken, 2026-11-13) | GM-29, GM-31 |
| S5 Etsy | Change email with steps | GM-16, GM-29, GM-31 |
| S9 Facebook | Other emails as one line with its link, and a task not covered | GM-16 |
| S10 GitHub | Other emails, and a task not covered | GM-16 |
| S12 Spotify | Any guide, matched by name | GM-32 |
