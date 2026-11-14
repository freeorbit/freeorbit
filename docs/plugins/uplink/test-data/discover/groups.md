# Discover and categorize: categories and order

GM-14 and GM-15, low risk. From `gmail-discover-scanned`, in the app, unless a row says unit.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-68 | Every row has exactly one of the nine categories; no `.test` row is Social, Work, Government, or Health | GM-14 | R-GM-89 | |
| C-GM-69 | S1 is Subscriptions, S5 Shopping, S9 Social, and S10 Work, each named by the shipped catalog | GM-14 | R-GM-89, R-GM-90 | |
| C-GM-70 | Unit, fixture v1: S2 is Finance, S3 Government, and S4 Health; S5 stays Shopping despite its subscription mail | GM-14 | R-GM-41 | |
| C-GM-71 | By kind: F1 and F9 are Finance, F2 Shopping, F3 Subscriptions, F4 Newsletters, and F5 to F8, F10, F11 Unsorted | GM-14 | R-GM-102 | |
| C-GM-72 | `gmail-discover-arranged`'s moves and order hold after pause, resume, and restart | GM-14, GM-15 | R-GM-106 | |
| C-GM-73 | Unit, v1 to v2: the moved service keeps the user's category; the unmoved one takes v2's | GM-14 | R-GM-105 | |
| C-GM-74 | The checklist explanation says groups and order are mine to change; it is not the assistant | GM-14, GM-15 | | |
| C-GM-75 | Groups go Finance, Government, Health, Subscriptions, Social, Work, Shopping, Newsletters, Unsorted, and the order says it is a suggestion | GM-15 | | |
| C-GM-76 | F1 (9) comes before F9 (4); Unsorted runs F6, F10, F5, F7, F11, F8 | GM-15 | R-GM-102 | |
| C-GM-77 | In `gmail-discover-added`, Lumen Credit Union is last in Unsorted | GM-15, GM-32 | | |
