# App test data: assistant datasets

### D6. Conversations

Covers: APP-16, APP-29, APP-30, APP-31
Starts from: `app-ai-on-no-model`, `app-ai-local`, `app-ai-cloud`, `app-two-chats`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Stand-ins | `models.test`, `llm.test`, `ollama.test`, each recording what it is sent (R-44) |
| Markers | Each typed question carries `APPCANARY-chat-NNNN` (R-03); Uplink's suggested model is in the app's list, Downlink names none |
