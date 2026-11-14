# App test data: assistant

Flows: Use a plugin's assistant
Covers: APP-16, APP-29, APP-30, APP-31.

All four are high risk. They rely on the `assistant-reply` classes in [formats.md](formats.md#input-classes). Every check reads only what the stand-ins were sent (R-APP-44). The shared rules used here: R-APP-03, R-APP-18, R-APP-20, R-APP-38, R-APP-44.

## Datasets

### DS-APP-6. Conversations

Covers: APP-16, APP-29, APP-30, APP-31
Starts from: `app-ai-on-no-model`, `app-ai-local`, `app-ai-cloud`, `app-two-chats`

| | |
| --- | --- |
| Seed and size | `1114`, medium |
| Stand-ins | `models.test`, `llm.test`, `ollama.test`, each recording what it is sent (R-APP-44) |
| Markers | Each typed question carries `APPCANARY-chat-NNNN` (R-APP-03); Uplink's suggested model is in the app's list, Downlink names none |

## Journey states

| State | What is already done |
| --- | --- |
| `app-two-chats` | `app-ai-cloud` with the local model in use: 3 messages with Uplink, 2 with Downlink, Uplink open |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-APP-62 | Every action the assistant offers has a plugin control that works with AI off | APP-16 |  | walk |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `recommended-model` | In the list | a listed model not downloaded; one downloaded | Card; no card | APP-30 | R-APP-20 |
| `recommended-model` | Not in the list | an unknown name; `https://models.test/x.gguf`; empty | No card, nothing reached | APP-30 | R-APP-20 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| as-01 | Uplink, Downlink, Uplink, with the panel closed between | Each conversation returns to its plugin; Downlink's record holds no Uplink canary | APP-16, APP-29 | R-APP-18 | stored in `app-two-chats`, switch |
| as-02 | Local, then cloud, then local, mid-conversation | Cloud's record holds no earlier message; back on local as G-APP-28 settles | APP-31 | R-APP-44 | stored in `app-two-chats`, switch |
| as-03 | Card: Download, cancel, then pick an Ollama model | The card is gone; the pick is in use | APP-30 | | typed at `app-ai-on-no-model`, pick |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-28 | gap | Never sent or stored | Back on the local model after cloud, are the messages from the cloud part sent to it? | APP-31 |
| G-APP-29 | gap | Workspaces | Switching plugins while a reply is still arriving: where does the rest of the reply go? | APP-16, APP-29 |
