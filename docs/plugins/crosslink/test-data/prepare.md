# Crosslink test data: prepare

Flows: Overview, Prepare
Covers: PW-01, PW-02, PW-03, PW-04

## Datasets

Uses DS-PW-01 ([move.md](move.md)). PW-03 and PW-04 read only the shipped manager data and guides, and start from `pw-ticked` and `pw-manager-picked`.

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `pw-overview-open-export` | Exports brought in and not deleted: none (from `pw-exported`), Chrome's, or Chrome's and Edge's × a restart before opening | With one open, the suggested step is deleting it, named by its source, first.<br>• with none, the source furthest along in Move<br>• the same after a restart<br>• a refused file is never suggested: nothing of it was kept | PW-01 | | stored in `pw-brought-in`, then open the overview |
| `pw-remove-source` | Chrome's sites, each with one reason to stay or none:<br>• another source, a star, a task, or sent to Downlink<br>• × its export open or deleted<br>• × the offer to delete taken or declined<br>• × a kill mid-removal, then a restart (R-APP-42) | With the export open, its file and folder are named, and delete offered first:<br>• taken, only that file goes, and the decoys are unchanged<br>• declined, Chrome is still removed, and its file stays where it is<br>• sites with a reason stay, saying they came from a removed source<br>• R-PW-10's scan finds nothing else of Chrome's<br>• after a kill, Chrome is wholly there or wholly gone | PW-02 | R-PW-08, R-PW-10 | stored in `pw-mixed-reasons`, then remove Chrome |
| `pw-apple-off-mac` | Windows or Linux × Safari or Apple Passwords × its export guide and its import guide | Each says to export and import on the Mac; no step asks me to move the file to this computer. Its bring-in step offers no file to pick | PW-02, PW-05 | | stored in `pw-off-mac`, then open each step |

## Journey states

| State | What is already done |
| --- | --- |
| `pw-fresh` | Crosslink on; nothing ticked |
| `pw-ticked` | Tamsin's six sources ticked and named ([core.md](core.md#personas)); no manager picked |
| `pw-manager-picked` | From `pw-ticked`: Bitwarden picked; set-up not marked |
| `pw-prepared` | From `pw-manager-set-up` ([codes.md](codes.md)): Ente Auth chosen for codes, so Prepare is done |
| `pw-off-mac` | `pw-ticked` with Safari and Apple Passwords also ticked, on Windows, and the same on Linux |
| `pw-mixed-reasons` | From `pw-brought-in` ([move.md](move.md)), with Downlink installed and on.<br>• of Chrome's sites no other source holds: one starred, one with a done task<br>• one sent to Downlink, the rest with no reason |

## Gaps

No open gaps: G-PW-02 and G-PW-03 are answered in PW-02.9 and PW-06.15 (D-PW-032, D-PW-033).
