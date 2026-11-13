# Discover and categorize: categories and order

GM-14 and GM-15, low risk. From `gmail-discover-scanned`, in the app, unless a row says unit.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Every row has exactly one of the nine categories | GM-14 | |
| S1 is Subscriptions, S5 Shopping, S9 Social, and S10 Work, each named by the shipped catalog | GM-14 | R-89, R-90 |
| Unit, fixture v1: S2 is Finance, S3 Government, and S4 Health; S5 stays Shopping despite its subscription mail | GM-14 | R-41 |
| By kind: F1 and F9 are Finance, F2 Shopping, F3 Subscriptions, and F4 Newsletters | GM-14 | R-102 |
| F5, F6, F7, F8, F10, and F11 are Unsorted | GM-14 | R-102 |
| No `.test` row is Social, Work, Government, or Health | GM-14 | R-89 |
| `gmail-discover-arranged`'s moves and order hold after pause, resume, and restart | GM-14, GM-15 | R-106 |
| Unit, v1 to v2: the moved service keeps the user's category; the unmoved one takes v2's | GM-14 | R-105 |
| The checklist explanation says groups and order are mine to change; it is not the assistant; hidden stays hidden after a restart until brought back | GM-14, GM-15 | R-106 |
| Groups go Finance, Government, Health, Subscriptions, Social, Work, Shopping, Newsletters, Unsorted | GM-15 | |
| F1 (9) comes before F9 (4); Unsorted runs F6, F10, F5, F7, F11, F8 | GM-15 | R-102 |
| The order says it is a suggestion | GM-15 | |
| In `gmail-discover-added`, Lumen Credit Union is last in Unsorted | GM-15, GM-32 | |
| All of the above with AI off and no model | GM-14, GM-15 | R-27 |
