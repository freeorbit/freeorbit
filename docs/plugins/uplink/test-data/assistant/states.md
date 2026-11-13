# Optional assistant: states

Fixed today 2026-11-13. AI on, with the model stub, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-ask-providers` | `gmail-provider-file-picked` with AI on and the model stub. One provider picked |
| `gmail-ask-why` | `gmail-discover-scanned` with AI on and the model stub |
| `gmail-ask-guides` | `gmail-updates-own-guides` with AI on, the model stub, and both MCP stubs connected and allowed for Uplink |
| `gmail-ask-claude` | `gmail-updates-own-guides` with AI on, Claude as the model through the Claude stub, no MCP tools |
| `gmail-ask-notify` | `gmail-notify-ready` with AI on and the model stub; the template body edited once |
| `gmail-ask-providers-no-model` | `gmail-provider-file-picked` with AI on and no model connected: no model stub and no Claude stub. One provider picked; the panel closed |
| `gmail-ask-why-no-model` | `gmail-discover-scanned` with AI on and no model connected: no model stub and no Claude stub. The panel closed |
| `gmail-ask-guides-ask` | `gmail-ask-guides`, with both MCP stubs connected and set to ask each time for Uplink, not allowed |
| `gmail-ask-guides-no-tools` | `gmail-updates-own-guides` with AI on and the model stub. No MCP server connected; the search and read stubs are not started. The panel closed |
| `gmail-ask-guides-mine-over-ours` | `gmail-ask-guides`, plus my own S5 Change email sections.<br>• Saved over our shipped guide as it still is<br>• Two steps, a `.invalid` link button, canary `DLPH-D24-CANARY-OWN-1`, no sources<br>• No "Our guide was updated" note, and S1 still shows ours<br>• Needs the shipped Etsy guide (R-90) |
