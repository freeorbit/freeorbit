# Optional assistant: side asks

GM-05, GM-28, and GM-30 are low risk: checks only.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-49 | With AI off, the provider list has no suggested prompts, no Explain, and no locked control | GM-05 | R-GM-27 | |
| C-GM-50 | With AI on, the prompts cover two providers on screen, a custom domain, and encryption; one can be sent, or a question typed | GM-05 | | |
| C-GM-51 | After `asst-compare`, the rows, their order, and the pick are unchanged.<br>• So after turning AI off<br>• So after closing the panel in `gmail-ask-providers-no-model` | GM-05 | | |
| C-GM-52 | The request holds only the facts of the providers on screen | GM-05 | R-GM-78 | |
| C-GM-53 | In `gmail-ask-providers-no-model`, the rows, their order, and the pick match AI off; the panel says no model is connected, as frame `gm-ai-no-model` shows, and nothing is sent | GM-05 | R-GM-74 | |
| C-GM-54 | With AI off, the row shows its category and the kinds that matched | GM-28 | | |
| C-GM-55 | `asst-why` shows next to the explanation; the category stays until the user moves it.<br>• Turning AI off leaves the row and its status<br>• Closing the panel in `gmail-ask-why-no-model` returns to the same row, explanation, and status | GM-28 | | |
| C-GM-56 | In `gmail-ask-why-no-model`, the row shows its category and kinds; asking sends nothing, and the category and status stay | GM-28 | R-GM-74 | |
| C-GM-57 | With AI off, the template has both addresses and can be edited | GM-30 | R-GM-27 | |
| C-GM-58 | `asst-draft` replaces the body only when asked; Discard returns to the template; turning AI off keeps the body last edited | GM-30 | | |
| C-GM-59 | The send stand-in logs nothing until the GM-20 confirmation | GM-30 | R-GM-32 | |
