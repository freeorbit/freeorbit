# Downlink test data: matching, editing, and removing a typed company

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| A typed `moss & pike` opens the Moss & Pike already on my list, and adds no second row | DR-04 | R-54 |
| A typed `Quillon Bank` with my email `privacy@quillon-own.test`, on the list but not on my list, uses the list entry and says so, with my email as its contact | DR-04 | |
| I can edit Moss & Pike's contact | DR-04 | |
| Remove asks first, and says its requests go with it | DR-04, DR-17 | |
| At `downlink-hand-sent`, editing the email leaves the sent request's address, and its letter as sent, as they were | DR-04 | R-34 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pr-09 | Names `MOSS & PIKE`, two spaces + `Moss & Pike` + a tab, and U+00A0 + `Moss & Pike` + U+3000 | Each opens the Moss & Pike already on my list | DR-04 | R-54, R-63 | typed at `downlink-four-not-sent`, Save |
| pr-10 | Names `Moss  & Pike`, with a double space inside, `Bücherwurm` typed in NFD against the NFC entry, and `Kühn Ệlan Ñ` typed NFC to add it, then NFD | `Moss  & Pike` is new. `Bücherwurm` in NFD uses the list entry and says so. The NFD `Kühn Ệlan Ñ` opens the first one | DR-04 | R-53, R-54 | typed at `downlink-four-not-sent`, Save |
| pr-11 | `quillon bank`, typed with my own email `privacy@quillon-own.test` | The list entry is used and says so, with my typed `privacy@quillon-own.test` as its contact | DR-04 | R-17 | typed at `downlink-four-not-sent`, Save |
| pr-12 | Save pressed twice quickly, and the app quit between Save and the row showing | One row at most. After a restart there is a whole row or none | DR-04 | R-22 | typed at `downlink-four-not-sent`, Save |
| pr-13 | Email changed after send, with a canary in the old and the new value | The letter as sent still holds the old value and `DLCANARY-D21-1`, byte for byte | DR-04 | R-34 | stored in `downlink-hand-sent`, Edit |
| pr-14 | Removing Moss & Pike, with a canary in every field and in its request | It asks first, naming the request. Afterwards no canary from it is on disk | DR-04, DR-17 | R-08, R-35 | stored in `downlink-hand-sent`, Remove |
