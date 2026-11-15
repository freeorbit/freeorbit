# Watch and retire: add services the snapshot missed

GM-21 is high risk (outside input). DS-GM-37 runs over DS-GM-39. The newer-Takeout path is in [newer-takeout](#input-classes), and when the watch reads in [reads](#input-classes). The message classes are `message` in [formats.md](../formats.md).

GM-21 is high risk (outside input). When the new Inbox cannot be read (DS-GM-39 `proton`), a newer Takeout is read only to look for new senders.

GM-21 is high risk (outside input). DS-GM-37 runs over DS-GM-39, on a controlled clock. What one read proposes is in [watch.md](watch.md).

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `inbox-read` | Sign-in refused | `imap-auth-refused` | Says the Inbox could not be read; no proposal; watching stays on; no password canary shown | GM-21 | R-GM-25 |
| `newer-takeout` | Prepare's own archive | The archive Prepare read, brought in again | No proposal; first archive byte-equal | GM-21 | R-GM-148 |
| `newer-takeout` | Older by its stamp | An export stamp before Prepare's archive | Still read; only mail newer than the last scan counts | GM-21 | R-GM-148 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
