# App test data: cloud and remote models

Relies on the `service-address`, `api-key`, `openai-reply`, and `ollama-tags` classes in [formats.md](../formats.md#input-classes).

## Checks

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

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| ai-02 | `http://flip.test` resolves to 192.168.1.20 when saved, then 198.51.100.7 when used | As G-24 settles; never an http call to the public address | APP-14, APP-17 | R-09, R-32 | typed at `app-ai-on-no-model`, connect |
