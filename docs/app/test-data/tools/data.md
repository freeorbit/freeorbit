# App test data: tools datasets

### D7. Tool servers

Covers: APP-32, APP-33
Starts from: `app-ai-local`, `app-tools-two`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Stand-ins | R-50's two servers: `tools.test` with 1 search tool, `tools-far.test` with a search and a page reader; a model stand-in whose reply asks for a tool call |
| Markers | Tool text carries `APPCANARY-tool-NNNN` instruction canaries |
