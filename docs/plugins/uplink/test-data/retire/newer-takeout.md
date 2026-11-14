# Watch and retire: a newer Takeout

GM-21 is high risk (outside input). When the new Inbox cannot be read (DS-GM-39 `proton`), a newer Takeout is read only to look for new senders.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-199 | `gmail-watch-unreadable` says a newer Takeout can be brought in | GM-21 | R-GM-130 | |
| C-GM-200 | `gmail-watch-newer-takeout` proposes N2, N3, and N6, and the first archive's records are byte-equal | GM-21 | R-GM-148, R-GM-94 | |
| C-GM-201 | A newer Takeout in `takeout-archive`'s Damaged container or Not a Takeout class fails with a reason, proposes nothing, and leaves the first archive byte-equal | GM-21 | R-GM-94, R-GM-148 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `newer-takeout` | Prepare's own archive | The archive Prepare read, brought in again | No proposal; first archive byte-equal | GM-21 | R-GM-148 |
| `newer-takeout` | Older by its stamp | An export stamp before Prepare's archive | Still read; only mail newer than the last scan counts | GM-21 | R-GM-148 |
