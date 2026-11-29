---
layout: ../../layouts/Doc.astro
title: The assistant
description: Turn on Freeorbit's optional assistant, choose where it runs, and use Claude within a cap.
order: 5
---

The assistant is off at first, and every plugin works without it. Turn it on in Settings, under Assistant. See [the assistant page](/assistant/) for what each way sends and costs.

## Where it runs

- **On this computer.** Download the recommended model, about 5 GB from Hugging Face and GitHub, needing about 8 GB of memory. You see the size before it starts, can cancel, and can remove it later. Or point it at your own Ollama.
- **Ollama on another computer.** Under Advanced, give its address. Outside your own network it must use https.
- **A cloud service.** An address that speaks the OpenAI-compatible API, and your key. Choosing it asks you to confirm what leaves.
- **Claude, by Anthropic.** Paste an API key from the Claude console. A Claude subscription is not an API key.

![Settings, Assistant: on, with a model on this computer.](../../../../media/assistant-settings-dark.png)

## What it does

In each plugin, the assistant answers questions about the step you are on and offers help with fixed tasks, such as drafting the message to your contacts or reading a company's reply. What it suggests waits for you to accept it. Your chats are kept in memory only.

## Claude, and what it costs

Uplink's Guides tab can ask Claude to find or check the steps for the services you tick. Before a run you see what is sent for each service, an estimate, and a cap: no new service starts once the next one could pass it. Settings shows what Freeorbit has spent on Claude each month; the Claude console holds your true bill.

## Tool servers

Under Advanced, connect tool servers you run yourself, speaking MCP over HTTP, so a local model can search the web your way. A plugin's fixed steps make every call, and what a tool returns cannot change your data.
