# Optional assistant: rules

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-GM-74 | Stand-ins | A non-Claude model is a loopback stub that plays scripted replies by name speaking the Ollama API, or OpenAI-compatible chat for a cloud model | GM-05, GM-28, GM-29, GM-30 | 2026-11-13 |
| R-GM-75 | Stand-ins | The MCP search and read stubs (R-GM-64) are connected and allowed one at a time, so one home runs both, either, neither, and none connected | GM-29 | 2026-11-13 |
| R-GM-76 | Trust | A search reply mixes https on the service's site, https elsewhere, `http:`, a subdomain, a confusable or Punycode lookalike (TS #39), and more than three https results | GM-29 | 2026-11-13 |
| R-GM-77 | Trust | Model replies plant broken steps (punctuation alone, stray code, HTML and script, empty), non-https links, and links with userinfo or a port | GM-29 | 2026-11-13 |
| R-GM-78 | Never sent or stored | Each model request is compared field by field with what its story allows; for GM-28 and GM-30, the row's name, category, and kinds, or both addresses and the body | GM-05, GM-28, GM-29, GM-30 | 2026-11-13 |
| R-GM-79 | Evidence and citations | Each stub page carries `DLPH-D24-PAGE-<n>`, so a source counts only when the read stub's log shows that page was read | GM-29 | 2026-11-13 |
| R-GM-92 | Input shape | The model-reply limit is tested at exactly 256 KB and one byte over.<br>• Measured as the bytes the stub sends<br>• Over the limit is refused with a message; nothing is saved | GM-29 | 2026-11-13 |
| R-GM-93 | Stand-ins | Each MCP stub (R-GM-75) can also be set to ask each time; it logs a request only after that ask is allowed | GM-29 | 2026-11-13 |
| R-GM-224 | Stand-ins | The model stub and the MCP search and read stubs each send, by script name:<br>• An error, a timeout, or a cut-off reply<br>• A reply not in their API's shape | GM-29 | 2026-11-14 |
