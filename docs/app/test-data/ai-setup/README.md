# App test data: AI setup

Flows: Turn AI on later
Covers: APP-12, APP-13, APP-14, APP-15, APP-17. APP-44 waits for its chunk.

APP-13, APP-14, and APP-17 are high risk. They rely on the `service-address`, `api-key`, `openai-reply`, `ollama-tags`, and `model-file` classes in [formats.md](../formats.md#input-classes).

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | The area's rules |
| [data.md](data.md) | D5, the model stand-ins |
| [states.md](states.md) | Its journey states |
| [local.md](local.md) | AI on, local download, the panel button: checks and edge cases |
| [cloud.md](cloud.md) | Cloud, Ollama elsewhere, the default model: checks and edge cases |
| [gaps.md](gaps.md) | Open questions |
