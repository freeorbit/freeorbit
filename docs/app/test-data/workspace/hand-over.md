# App test data: hand a list over

Relies on the `handover-payload` classes in [formats.md](../formats.md#input-classes).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-37 | The offer names Downlink, and shows only while Downlink is installed and on | APP-37 | | |
| C-38 | The preview lists every item and field; items left out are not in the payload | APP-37 | R-36 | |
| C-39 | Nothing reaches Downlink before approve; cancel passes nothing | APP-37 | R-40 | |
| C-40 | After approve the app says how many went and offers to open Downlink; Downlink says how many were new | APP-37 | | |
| C-41 | Downlink's copy is the approved subset, once; no R-47 canary or left-out item is in its store | APP-37 | R-36, R-47 | |
| C-42 | A hand-over outside the declared send and receive lines is refused, and nothing passes | APP-37 | R-36 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ho-01 | Downlink turned off, or uninstalled, between preview and approve | Refused; nothing passes; Uplink unchanged | APP-37 | R-40 | typed at `app-handover-preview`, approve |
| ho-02 | Kill after approve, at the first item and before the last; at 40 and 400 | As G-18 settles; never an item twice | APP-37 | R-42 | stored in `app-handover-preview`, approve |
| ho-03 | Approve pressed twice quickly; the same list approved again later | One delivery for each approve; the second counts 0 new | APP-37 | R-36 | typed at `app-handover-preview`, approve |
