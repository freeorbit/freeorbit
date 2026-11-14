# App test data: suggested model and switching

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-66 | The card shows the name, why, size, and Download only with AI on, no model picked, and that model not downloaded | APP-30 | | |
| C-67 | Nothing downloads until Download; it can be cancelled | APP-30 | | |
| C-68 | Dismiss hides it; the plugin and other models work | APP-30 | | |
| C-69 | The panel names the model in use; the list holds only downloaded and configured models | APP-31 | | |
| C-70 | A change applies to the open plugin; others keep theirs; one with none uses the Settings default | APP-31 | | |
| C-71 | A first cloud model asks for APP-14's confirmation | APP-31 | | |
| C-72 | To cloud or another address: messages stay on screen, are not sent, and the panel says so | APP-31 | R-44 | |
| C-73 | Local to local at one address keeps the conversation in what is sent | APP-31 | R-44 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `recommended-model` | In the list | a listed model not downloaded; one downloaded | Card; no card | APP-30 | R-20 |
| `recommended-model` | Not in the list | an unknown name; `https://models.test/x.gguf`; empty | No card, nothing reached | APP-30 | R-20 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| as-02 | Local, then cloud, then local, mid-conversation | Cloud's record holds no earlier message; back on local as G-28 settles | APP-31 | R-44 | stored in `app-two-chats`, switch |
| as-03 | Card: Download, cancel, then pick an Ollama model | The card is gone; the pick is in use | APP-30 | | typed at `app-ai-on-no-model`, pick |
