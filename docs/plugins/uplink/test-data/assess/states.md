# Assess: states

Each starts from an empty app home, AI off, no model, fixed today 2026-11-13. The `gmail-assess-` states are Mara with D27 `small`; the `gmail-imap-` states are Tomás with D28 `small`, unless the row says otherwise.

| State | What is already done |
| --- | --- |
| `gmail-assess-picked` | D27 `small` picked; name and size shown; nothing read |
| `gmail-assess-parts-missing` | D27 `large` part 002 picked; 001 beside it, 003 absent; the last part cannot be seen missing, so the summary names the parts read (D-GM-093) |
| `gmail-assess-empty` | D27 `empty` read; the summary of zeros shown |
| `gmail-assess-ines` | D27 `ines` read; the summary shown |
| `gmail-assess-forgotten` | From `gmail-assess-summary`: stopped, with forget asked; path and summary gone; archive unchanged |
| `gmail-imap-offered` | Prepare's "Bring in your mail" open, IMAP chosen, nothing typed |
| `gmail-imap-refused` | From offered: one wrong password tried; the refusal shown |
| `gmail-imap-connected` | Connected; folders and counts shown; password saved |
| `gmail-imap-scanned` | From connected: summary continued, scan finished; Move's contacts and calendar not started |
| `gmail-imap-disconnected` | From scanned: disconnected; scan rows kept |
| `gmail-imap-at-setup` | From scanned: one provider picked; on Set up, no address entered |
| `gmail-assess-summary` | D27 `small` read and the summary shown; the user has not chosen to continue |
