# App test data: AI setup datasets

### D5. Model stand-ins

Covers: APP-12, APP-13, APP-14, APP-15, APP-17
Starts from: `app-small`, `app-ai-on-no-model`, `app-model-partial`, `app-ai-local`, `app-ai-cloud`, `app-ollama-remote`

| | |
| --- | --- |
| Seed and size | `1114`; model stand-in of 2 MiB at small, 48 MiB at large |
| Stand-ins | `models.test` (R-27); `llm.test` (R-28); `ollama.test` (R-30) with 3 models; the keychain stand-in (R-41) |
| Markers | Keys `APPCANARY-key-0001` and `-0002`; plugin data markers must not reach any stand-in except the fixed test message's record |
