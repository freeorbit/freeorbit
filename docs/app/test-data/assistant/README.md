# App test data: assistant

Flows: Use a plugin's assistant
Covers: APP-16, APP-29, APP-30, APP-31.

All four are high risk. They rely on the `assistant-reply` classes in [formats.md](../formats.md#input-classes). Every check reads only what the stand-ins were sent (R-44). The shared rules used here: R-03, R-18, R-20, R-38, R-44.

| File | Holds |
| --- | --- |
| [data.md](data.md) | D6, conversations |
| [states.md](states.md) | Its journey states |
| [context.md](context.md) | Context and conversations: checks and edge cases |
| [models.md](models.md) | Suggested model and switching: checks, classes, edge cases |
| [gaps.md](gaps.md) | Open questions |
