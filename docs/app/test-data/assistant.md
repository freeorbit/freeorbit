# App test data: assistant

Flows: Use a plugin's assistant
Covers: APP-16, APP-29, APP-30, APP-31.

All four are high risk. They rely on the `assistant-reply` classes in [formats.md](formats.md#input-classes). Every check reads only what the stand-ins were sent (R-44). The shared rules used here: R-03, R-18, R-20, R-38, R-44.

## Datasets

### D6. Conversations

Covers: APP-16, APP-29, APP-30, APP-31
Starts from: `app-ai-on-no-model`, `app-ai-local`, `app-ai-cloud`, `app-two-chats`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Stand-ins | `models.test`, `llm.test`, `ollama.test`, each recording what it is sent (R-44) |
| Markers | Each typed question carries `APPCANARY-chat-NNNN` (R-03); Uplink's suggested model is in the app's list, Downlink names none |

## Journey states

| State | What is already done |
| --- | --- |
| `app-two-chats` | `app-ai-cloud` with the local model in use: 3 messages with Uplink, 2 with Downlink, Uplink open |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-61 | With Uplink open, what is sent holds Uplink's instructions and no `APPMARK-downlink-` value; after a switch, the reverse | APP-16 | R-18, R-44 | |
| C-62 | Every action the assistant offers has a plugin control that works with AI off | APP-16 | | walk |
| C-63 | The panel shows the plugin's instructions, read-only | APP-29 | | |
| C-64 | A typed question or the Explain button is sent after the plugin's instructions | APP-29 | R-44 | |
| C-65 | A conversation stays with its plugin through closing the panel and switching away and back; quitting ends it | APP-29 | R-03 | |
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
| as-01 | Uplink, Downlink, Uplink, with the panel closed between | Each conversation returns to its plugin; Downlink's record holds no Uplink canary | APP-16, APP-29 | R-18 | stored in `app-two-chats`, switch |
| as-02 | Local, then cloud, then local, mid-conversation | Cloud's record holds no earlier message; back on local as G-28 settles | APP-31 | R-44 | stored in `app-two-chats`, switch |
| as-03 | Card: Download, cancel, then pick an Ollama model | The card is gone; the pick is in use | APP-30 | | typed at `app-ai-on-no-model`, pick |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-28 | gap | Never sent or stored | Back on the local model after cloud, are the messages from the cloud part sent to it? | APP-31 |
| G-29 | gap | Workspaces | Switching plugins while a reply is still arriving: where does the rest of the reply go? | APP-16, APP-29 |
