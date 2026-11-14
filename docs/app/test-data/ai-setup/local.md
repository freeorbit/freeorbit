# App test data: AI on and local models

Relies on the `model-file` classes in [formats.md](../formats.md#input-classes).

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-43 | A fresh install has AI off, no model file, no keychain entry, and no runner | APP-12 | | |
| C-44 | AI on then off keeps progress, and text edited by hand stays edited | APP-12 | R-40 | |
| C-45 | The download is offered only after AI on and the local default; size, memory, and sites shown first, then progress | APP-13 | | |
| C-46 | Cancel leaves AI off or back at the choice; the plugin works | APP-13 | | |
| C-47 | Once done, the model is in the Model list only after it answered | APP-13 | R-27 | |
| C-48 | Remove gives the space back; the plugin works | APP-13 | | |
| C-49 | Memory under the need warns and does not block; at the need, no warning | APP-13 | R-49 | |
| C-50 | AI off: no panel, no button. AI on: a top-right button, outlined closed, filled open, in one place; closing keeps phase, data, and actions | APP-15 | | |
| C-51 | Ollama answering at the address: I pick a default model; no download is offered | APP-17 | R-30 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ai-01 | Kill at 1 byte, half, and the last byte; host with and without range support | Next launch carries on; the file passes its hash; without range, as G-22 settles | APP-13 | R-27, R-42 | stored in `app-model-partial`, relaunch |
