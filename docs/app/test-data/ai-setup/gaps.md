# App test data: AI setup gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-22 | gap | Stand-ins | When the model host cannot resume, does the next launch start over or fail? | APP-13 |
| G-23 | gap | State | Does Cancel keep the part downloaded for later, or delete it? | APP-13 |
| G-24 | gap | Trust | Is http allowed for a name that resolves to both a private and a public address, or changes between save and use? | APP-14, APP-17 |
| G-25 | gap | Input shape | Are blanks around a pasted key or address trimmed, and is an empty key sent? | APP-14 |
| G-26 | gap | Never sent or stored | An address with a user and password in it (`https://u:p@llm.test`): refused, or kept like a key? | APP-14, APP-17 |
| G-27 | gap | State | Ollama answers with no models: offer the download, or say it has none? | APP-17 |
