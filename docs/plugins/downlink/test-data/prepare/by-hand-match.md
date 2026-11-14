# Downlink test data: matching, editing, and removing a typed company

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-125 | Each `company-name` matching class in [by-hand.md](by-hand.md) gets its outcome: the same name opens that company, a list entry's name uses that entry and says so, any other name is new | DR-04 | R-DR-53, R-DR-54 | |
| C-DR-126 | I can edit Moss & Pike's contact | DR-04 | | |
| C-DR-127 | Remove asks first, and says its requests go with it | DR-04, DR-17 | | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pr-12 | Save pressed twice quickly, and the app quit between Save and the row showing | One row at most. After a restart there is a whole row or none | DR-04 | R-DR-22 | typed at `downlink-four-not-sent`, Save |
| pr-13 | Email changed after send, with a canary in the old and the new value | The sent request keeps the old address. Its letter as sent still holds the old value and `DLCANARY-D21-1`, byte for byte | DR-04 | R-DR-34 | stored in `downlink-hand-sent`, Edit |
| pr-14 | Removing Moss & Pike, with a canary in every field and in its request | It asks first, naming the request. Afterwards no canary from it is on disk | DR-04, DR-17 | R-DR-08, R-DR-35 | stored in `downlink-hand-sent`, Remove |
