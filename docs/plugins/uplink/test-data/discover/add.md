# Discover and categorize: add by name

GM-32, low risk. From `gmail-discover-scanned` unless a row names `gmail-discover-added`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| "Lumen Credit Union", added at the bottom, is a to-do row in Unsorted that says I added it | GM-32 | |
| A name that is empty, or only space, tab, U+00A0, or U+3000, adds nothing | GM-32 | R-71 |
| "  NETFLIX " adds nothing, opens S1, and says it is already on my list | GM-32 | R-71 |
| In `gmail-discover-added`, "lumen credit union" adds nothing and opens Lumen | GM-32 | R-71 |
| "  spotify " shows the shipped Spotify guide | GM-32 | R-90 |
| Lumen's open service says no mail is behind it, with no domains or addresses | GM-32 | |
| Lumen can be moved, marked, and given an own guide | GM-32 | |
| Remove asks first, and says the status and own guide go too; scanned rows have no Remove | GM-32 | |
| Added services survive a restart | GM-32 | R-106 |
| "山田 Bank", the long persona name, and `=SUM(A1)` are shown as typed | GM-32 | R-55, R-71 |
| All of the above with AI off and no model | GM-32 | R-27 |
