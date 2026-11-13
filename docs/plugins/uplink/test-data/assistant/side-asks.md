# Optional assistant: side asks

GM-05, GM-28, and GM-30 are low risk: checks only.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| With AI off, the provider list has no suggested prompts, no Explain, and no locked control | GM-05 | R-27 |
| With AI on, the prompts cover two providers on screen, a custom domain, and encryption; one can be sent, or a question typed | GM-05 | |
| After `asst-compare`, the rows, their order, and the pick are unchanged | GM-05 | |
| The request holds only the facts of the providers on screen | GM-05 | R-78 |
| Turning AI off returns to the same list and the same pick | GM-05 | |
| In `gmail-ask-providers-no-model`, the rows, their order, and the pick match AI off; the panel says no model is connected, as frame `gm-ai-no-model` shows, and nothing is sent | GM-05 | R-74 |
| Closing the panel in `gmail-ask-providers-no-model` returns to the same list and the same pick | GM-05 | |
| With AI off, the row shows its category and the kinds that matched | GM-28 | |
| `asst-why` shows next to the explanation; the category stays until the user moves it | GM-28 | |
| The request holds no canary of R-21 | GM-28 | R-21, R-78 |
| Turning AI off leaves the row and its status | GM-28 | |
| In `gmail-ask-why-no-model`, the row shows its category and kinds; asking sends nothing, and the category and status stay | GM-28 | R-74 |
| Closing the panel in `gmail-ask-why-no-model` returns to the same row, explanation, and status | GM-28 | |
| With AI off, the template has both addresses and can be edited | GM-30 | R-27 |
| `asst-draft` replaces the body only when asked; Discard returns to the template | GM-30 | |
| The send stand-in logs nothing until the GM-20 confirmation | GM-30 | R-32 |
| Turning AI off keeps the body last edited | GM-30 | |
| The request holds no contact-name canary | GM-30 | R-21, R-78 |
