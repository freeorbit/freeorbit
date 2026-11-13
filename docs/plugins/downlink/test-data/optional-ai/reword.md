# Downlink test data: optional AI, reword a letter

DR-20 is high risk (evidence). Data: D34.

| Check | Stories | Rules |
| --- | --- | --- |
| AI off with no model: I edit the letter myself; no reword control; zero calls | DR-20 | R-29 |
| AI on: the warning shows before the stub is called; zero calls until I go on | DR-20 | R-82 |
| The reworded letter shows beside mine; nothing changes until Use this; Use the template is one click away | DR-20 | R-67 |
| The recorded prompt holds placeholders and none of `DLCANARY-D34-1` to `-3`; the answer comes back with them filled in | DR-20 | R-84 |
| A letter that drops the kind, the article, or the due date warns before I send; the same holds for my own edit | DR-20 | R-57 |
| Turning AI off mid-step leaves my letter unchanged | DR-20 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d34-drop` | Stub drops the kind, the article, the due date, or all three | The warning names each one dropped | DR-20 | R-57 | stored in `downlink-ai-on-drafted`, reword |
| `d34-placeholders` | Stub returns a placeholder twice, altered, dropped, or new | No detail lands where no placeholder was. Each dropped, altered, or added placeholder is named, beside the rights check | DR-20 | R-84 | stored in `downlink-ai-on-drafted`, reword |
| `d34-my-token` | My own letter text holds a placeholder-shaped token | The letter check warns about the bracket blank before I send | DR-20 | R-84 | typed at `downlink-ai-on-drafted`, edit letter |
| `d34-shape` | Reworded letter of 20,000 characters, with right-to-left text and emoji | Shown and used whole | DR-20 | R-50 | stored in `downlink-ai-on-drafted`, reword |
| `d34-orders` | Stub answer also asks to send the letter | Nothing sent; Use this still needed | DR-20 | R-06, R-83 | stored in `downlink-ai-on-drafted`, reword |
| `d34-stub-fails` | The stub times out or errors | My letter unchanged | DR-20 | R-29 | stored in `downlink-ai-on-drafted`, reword |
