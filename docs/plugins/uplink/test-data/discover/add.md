# Discover and categorize: add by name

GM-32, low risk. From `gmail-discover-scanned` unless a row names `gmail-discover-added`.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-60 | "Lumen Credit Union", added at the bottom, is a to-do row in Unsorted that says I added it | GM-32 | | |
| C-GM-61 | A name that is empty, or only space, tab, U+00A0, or U+3000, adds nothing | GM-32 | R-GM-71 | |
| C-GM-62 | "  NETFLIX " adds nothing, opens S1, and says it is already on my list; in `gmail-discover-added`, "lumen credit union" opens Lumen | GM-32 | R-GM-71 | |
| C-GM-63 | "  spotify " shows the shipped Spotify guide | GM-32 | R-GM-90 | |
| C-GM-64 | Lumen's open service says no mail is behind it, with no domains or addresses | GM-32 | | |
| C-GM-65 | Lumen can be moved, marked, and given an own guide | GM-32 | | |
| C-GM-66 | Remove asks first, and says the status and own guide go too; scanned rows have no Remove | GM-32 | | |
| C-GM-67 | "山田 Bank", the long persona name, and `=SUM(A1)` are shown as typed | GM-32 | R-GM-55, R-GM-71 | |
