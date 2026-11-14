# App test data: AI setup

Flows: Turn AI on later
Covers: APP-12, APP-13, APP-14, APP-15, APP-17. APP-44 waits for its chunk.

APP-13, APP-14, and APP-17 are high risk. They rely on the `service-address`, `api-key`, `openai-reply`, `ollama-tags`, and `model-file` classes in [formats.md](formats.md#input-classes).

Shared rules used here: R-APP-02, R-APP-04, R-APP-08, R-APP-09, R-APP-16, R-APP-27, R-APP-28, R-APP-30, R-APP-32, R-APP-41, R-APP-42, R-APP-44.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-49 | Stand-ins | craft | The machine's memory is a value the test sets: above, at, and below the model's need | APP-13 | 2026-11-14 |

## Datasets

### DS-APP-5. Model stand-ins

Covers: APP-12, APP-13, APP-14, APP-15, APP-17
Starts from: `app-small`, `app-ai-on-no-model`, `app-model-partial`, `app-ai-local`, `app-ai-cloud`, `app-ollama-remote`

| | |
| --- | --- |
| Seed and size | `1114`; model stand-in of 2 MiB at small, 48 MiB at large |
| Stand-ins | `models.test` (R-APP-27); `llm.test` (R-APP-28); `ollama.test` (R-APP-30) with 3 models; the keychain stand-in (R-APP-41) |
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

| ID | Check | Setup | Stories | Rules | Level | By |
| --- | --- | --- | --- | --- | --- | --- |
| C-APP-52 | Cloud is not preselected; a second confirmation says prompts leave the machine | | APP-14 | | core+harm | |
| C-APP-53 | The confirmation comes the first time per address: a new address asks, the same one does not | | APP-14 | | likely+harm | |
| C-APP-54 | Connecting a cloud model sends one test message holding only the fixed test text and none of my plugin data | `APPMARK-` markers, `llm.test` record, `app-ai-on-no-model` | APP-14 | R-APP-44 | core+harm | |
| C-APP-55 | Connecting changes no model in use; the model joins the Settings and panel lists | | APP-14 | | likely | |
| C-APP-56 | The key is only in the keychain stand-in, never shown again; Remove deletes it there | keychain stand-in, `APPCANARY-key-0001` | APP-14 | R-APP-02, R-APP-41 | core+harm | |
| C-APP-57 | Back to local, or AI off, keeps plugin progress | `app-ai-cloud` | APP-14 | R-APP-40 | likely | |
| C-APP-58 | Ollama elsewhere: the app says what I ask goes to that address | `app-ollama-remote` | APP-17 | | core+harm | |
| C-APP-59 | A changed default keeps plugin data; a plugin's own choice wins | | APP-17 | R-APP-40 | likely | |
| C-APP-60 | AI settings open mid-journey, and the journey stays at the same item | | APP-17 | | likely | |

*AI on and local models.* Relies on the `model-file` classes in [formats.md](formats.md#input-classes).

| ID | Check | Setup | Stories | Rules | Level | By |
| --- | --- | --- | --- | --- | --- | --- |
| C-APP-43 | A fresh install has AI off, no model file, no keychain entry, and no runner | `app-empty` | APP-12 | | core | |
| C-APP-44 | AI on then off keeps progress, and text edited by hand stays edited | | APP-12 | R-APP-40 | core | |
| C-APP-45 | The download is offered only after AI on and the local default; size, memory, and sites shown first, then progress | `app-ai-on-no-model` | APP-13 | | core | |
| C-APP-46 | Cancel leaves AI off or back at the choice; the plugin works | | APP-13 | | likely | |
| C-APP-47 | Once done, the model is in the Model list only after it answered | `model-file` Matches class | APP-13 | R-APP-27 | core | |
| C-APP-48 | Remove gives the space back; the plugin works | `app-ai-local` | APP-13 | | likely | |
| C-APP-49 | Memory under the need warns and does not block; at the need, no warning | R-APP-49's memory values | APP-13 | R-APP-49 | likely | |
| C-APP-50 | AI off: no panel, no button. AI on: a top-right button, outlined closed, filled open, in one place; closing keeps phase, data, and actions | | APP-15 | | core | |
| C-APP-51 | Ollama answering at the address: I pick a default model; no download is offered | `app-ollama-remote`, `ollama.test` | APP-17 | R-APP-30 | core | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ai-02 | `http://flip.test` resolves to 192.168.1.20 when saved, then 198.51.100.7 when used | As G-APP-24 settles; never an http call to the public address | APP-14, APP-17 | R-APP-09, R-APP-32 | typed at `app-ai-on-no-model`, connect |
| ai-01 | Kill at 1 byte, half, and the last byte; host with and without range support | Next launch carries on; the file passes its hash; without range, as G-APP-22 settles | APP-13 | R-APP-27, R-APP-42 | stored in `app-model-partial`, relaunch |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-22 | gap | Stand-ins | When the model host cannot resume, does the next launch start over or fail? | APP-13 |
| G-APP-23 | gap | State | Does Cancel keep the part downloaded for later, or delete it? | APP-13 |
| G-APP-24 | gap | Trust | Is http allowed for a name that resolves to both a private and a public address, or changes between save and use? | APP-14, APP-17 |
| G-APP-25 | gap | Input shape | Are blanks around a pasted key or address trimmed, and is an empty key sent? | APP-14 |
| G-APP-26 | gap | Never sent or stored | An address with a user and password in it (`https://u:p@llm.test`): refused, or kept like a key? | APP-14, APP-17 |
| G-APP-27 | gap | State | Ollama answers with no models: offer the download, or say it has none? | APP-17 |
