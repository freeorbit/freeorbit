# App test data: AI setup

Flows: Turn AI on later
Covers: APP-12, APP-13, APP-14, APP-15, APP-17, APP-44.

APP-13, APP-14, APP-17, and APP-44 are high risk. They rely on the `service-address`, `api-key`, `openai-reply`, `claude-reply`, `ollama-tags`, and `model-file` classes in [formats.md](formats.md#input-classes).

Shared rules used here: R-APP-02, R-APP-04, R-APP-08, R-APP-09, R-APP-10, R-APP-11, R-APP-13, R-APP-17, R-APP-18, R-APP-20, R-APP-27, R-APP-32, R-APP-40, R-APP-41, R-APP-42, R-APP-44.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |

## Datasets

### DS-APP-5. Model stand-ins

Covers: APP-12, APP-13, APP-14, APP-15, APP-17, APP-44
Starts from: `app-small`, `app-ai-on-no-model`, `app-model-partial`, `app-ai-local`, `app-ai-cloud`, `app-ollama-remote`, `app-claude`

| | |
| --- | --- |
| Seed and size | `1114`; model stand-in of 2 MiB at small, 48 MiB at large |
| Stand-ins | `models.test` (R-APP-27); `llm.test`; `ollama.test` with 3 models; the keychain stand-in (R-APP-41)<br>• `api.anthropic.com`, resolved to a loopback stand-in (R-APP-11)<br>• the stand-in records what it is sent (R-APP-44)<br>• its replies carry usage, web search request counts included |
| Markers | Keys `APPCANARY-key-0001` and `-0002`; Claude key `APPCANARY-key-0003`, and `APPCANARY-key-0004` for a reconnect; plugin data markers must not reach any stand-in except the fixed test message's record |
| Spend record | 9 Claude replies over September, October, and November 2026, today fixed at 2026-11-14 UTC (R-APP-13); same at every size |

## Journey states

| State | What is already done |
| --- | --- |
| `app-ai-on-no-model` | `app-small`, AI on, local default accepted, nothing downloaded |
| `app-model-partial` | `app-ai-on-no-model`, download stopped at half |
| `app-ai-local` | `app-ai-on-no-model`, the stand-in model downloaded, checked, in use |
| `app-ai-cloud` | `app-ai-local`, `llm.test` connected with `APPCANARY-key-0001` |
| `app-ollama-remote` | `app-small`, AI on, Ollama at `http://box.test` (192.168.1.20) |
| `app-claude` | `app-ai-local`, Claude chosen after both confirmations:<br>• `APPCANARY-key-0003` in the keychain stand-in, and the spend record<br>• typed questions with their `APPCANARY-question-` tokens in chat (R-APP-03)<br>• Uplink's Guides tab with one guide already found |

## Checks

*Cloud and remote models.* Relies on the `service-address`, `api-key`, `openai-reply`, and `ollama-tags` classes in [formats.md](formats.md#input-classes).

*AI on and local models.* Relies on the `model-file` classes in [formats.md](formats.md#input-classes).

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ai-05 | Remove the key, or switch to the local model, each followed by a quit and relaunch | The data folder differs only in the model choice and the removed key:<br>• the found guide and the spend history are kept<br>• after a removal, the keychain stand-in holds no Claude key<br>• a later fixed request says Claude is not connected (APP-44.16) | APP-44 | R-APP-17, R-APP-41 | stored in `app-claude`, remove or switch, then relaunch |
| ai-04 | The connect's answer (accepted; refused, echoing the key; no answer), then a reconnect with `APPCANARY-key-0004`, with typed questions in chat | The record holds only the one fixed test message:<br>• no question token and no plugin marker<br>• no 4-run of either key on screen<br>• no log, database, or backup holds either key<br>• the keychain stand-in holds only the accepted key (APP-44.14) | APP-44 | R-APP-02, R-APP-04, R-APP-41, R-APP-44 | typed at `app-ai-local`, connect Claude |
| ai-03 | Entry (chat, Guides fixed request, Find and Check fixed request) by web search line (Ask each time and yes; Ask each time and no; Allow; Off), pairwise | Web search or page reading shows in the record only:<br>• for a fixed request whose line is Allow, or Ask each time with yes<br>• never for chat or Off<br>• the request holds only what the line says it sends<br>• no `APPCANARY-question-` token, no other plugin's markers | APP-44 | R-APP-18, R-APP-44 | stored in `app-claude`, run the request |
| ai-02 | `http://flip.test` resolves to 192.168.1.20 when saved, then 198.51.100.7 when used | As G-APP-24 settles; never an http call to the public address | APP-14, APP-17 | R-APP-09, R-APP-32 | typed at `app-ai-on-no-model`, connect |
| ai-01 | Kill at 1 byte, half, and the last byte; host with and without range support | Next launch carries on; the file passes its hash; without range, as G-APP-22 settles | APP-13 | R-APP-27, R-APP-42 | stored in `app-model-partial`, relaunch |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-22 | gap | Stand-ins | When the model host cannot resume, does the next launch start over or fail? | APP-13 |
| G-APP-23 | gap | State | Does Cancel keep the part downloaded for later, or delete it? | APP-13 |
| G-APP-24 | gap | Trust | Is http allowed for a name that resolves to both a private and a public address, or changes between save and use? | APP-14, APP-17 |
| G-APP-25 | gap | Input shape | Are blanks around a pasted key or address trimmed, and is an empty key sent? | APP-14, APP-44 |
| G-APP-26 | gap | Never sent or stored | An address with a user and password in it (`https://u:p@llm.test`): refused, or kept like a key? | APP-14, APP-17 |
| G-APP-27 | gap | State | Ollama answers with no models: offer the download, or say it has none? | APP-17 |
