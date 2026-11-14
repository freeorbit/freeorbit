# App test data: AI setup states

| State | What is already done |
| --- | --- |
| `app-ai-on-no-model` | `app-small`, AI on, local default accepted, nothing downloaded |
| `app-model-partial` | `app-ai-on-no-model`, download stopped at half |
| `app-ai-local` | `app-ai-on-no-model`, the stand-in model downloaded, checked, in use |
| `app-ai-cloud` | `app-ai-local`, `llm.test` connected with `APPCANARY-key-0001` |
| `app-ollama-remote` | `app-small`, AI on, Ollama at `http://box.test` (192.168.1.20) |
