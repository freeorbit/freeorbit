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

*AI on and local models.* Relies on the `model-file` classes in [formats.md](formats.md#input-classes).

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
