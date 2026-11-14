# App test data: AI setup

Flows: Turn AI on later
Covers: APP-12, APP-13, APP-14, APP-15, APP-17. APP-44 waits for its chunk.

APP-13, APP-14, and APP-17 are high risk. They rely on the `service-address`, `api-key`, `openai-reply`, `ollama-tags`, and `model-file` classes in [formats.md](formats.md#input-classes).

Shared rules used here: R-02, R-04, R-08, R-09, R-16, R-27, R-28, R-30, R-32, R-41, R-42, R-44.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-49 | Stand-ins | The machine's memory is a value the test sets: above, at, and below the model's need | APP-13 | 2026-11-14 |

## Datasets

### D5. Model stand-ins

Covers: APP-12, APP-13, APP-14, APP-15, APP-17
Starts from: `app-small`, `app-ai-on-no-model`, `app-model-partial`, `app-ai-local`, `app-ai-cloud`, `app-ollama-remote`

| | |
| --- | --- |
| Seed and size | `1114`; model stand-in of 2 MiB at small, 48 MiB at large |
| Stand-ins | `models.test` (R-27); `llm.test` (R-28); `ollama.test` (R-30) with 3 models; the keychain stand-in (R-41) |
| Markers | Keys `APPCANARY-key-0001` and `-0002`; plugin data markers must not reach any stand-in except the fixed test message's record |

## Journey states

| State | What is already done |
| --- | --- |
| `app-ai-on-no-model` | `app-small`, AI on, local default accepted, nothing downloaded |
| `app-model-partial` | `app-ai-on-no-model`, download stopped at half |
| `app-ai-local` | `app-ai-on-no-model`, the stand-in model downloaded, checked, in use |
| `app-ai-cloud` | `app-ai-local`, `llm.test` connected with `APPCANARY-key-0001` |
| `app-ollama-remote` | `app-small`, AI on, Ollama at `http://box.test` (192.168.1.20) |

## Checks

*Cloud and remote models.* Relies on the `service-address`, `api-key`, `openai-reply`, and `ollama-tags` classes in [formats.md](formats.md#input-classes).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-52 | Cloud is not preselected; a second confirmation says prompts leave the machine | APP-14 | | |
| C-53 | The confirmation comes the first time per address: a new address asks, the same one does not | APP-14 | | |
| C-54 | Connecting sends one request with the fixed text and no `APPMARK-` value | APP-14 | R-44 | |
| C-55 | Connecting changes no model in use; the model joins the Settings and panel lists | APP-14 | | |
| C-56 | The key is only in the keychain stand-in, never shown again; Remove deletes it there | APP-14 | R-02, R-41 | |
| C-57 | Back to local, or AI off, keeps plugin progress | APP-14 | R-40 | |
| C-58 | Ollama elsewhere: the app says what I ask goes to that address | APP-17 | | |
| C-59 | A changed default keeps plugin data; a plugin's own choice wins | APP-17 | R-40 | |
| C-60 | AI settings open mid-journey, and the journey stays at the same item | APP-17 | | |

*AI on and local models.* Relies on the `model-file` classes in [formats.md](formats.md#input-classes).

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
| ai-02 | `http://flip.test` resolves to 192.168.1.20 when saved, then 198.51.100.7 when used | As G-24 settles; never an http call to the public address | APP-14, APP-17 | R-09, R-32 | typed at `app-ai-on-no-model`, connect |
| ai-01 | Kill at 1 byte, half, and the last byte; host with and without range support | Next launch carries on; the file passes its hash; without range, as G-22 settles | APP-13 | R-27, R-42 | stored in `app-model-partial`, relaunch |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-22 | gap | Stand-ins | When the model host cannot resume, does the next launch start over or fail? | APP-13 |
| G-23 | gap | State | Does Cancel keep the part downloaded for later, or delete it? | APP-13 |
| G-24 | gap | Trust | Is http allowed for a name that resolves to both a private and a public address, or changes between save and use? | APP-14, APP-17 |
| G-25 | gap | Input shape | Are blanks around a pasted key or address trimmed, and is an empty key sent? | APP-14 |
| G-26 | gap | Never sent or stored | An address with a user and password in it (`https://u:p@llm.test`): refused, or kept like a key? | APP-14, APP-17 |
| G-27 | gap | State | Ollama answers with no models: offer the download, or say it has none? | APP-17 |
