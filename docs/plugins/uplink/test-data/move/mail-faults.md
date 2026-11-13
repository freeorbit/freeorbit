# Move: mail copy edge cases

GM-07 is high risk (outside input). D32 to the provider stand-in, unless a row says otherwise.

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `mailcopy-two-folders` | A message labelled Inbox and a user label, both ticked | Kept once in each folder | GM-07 | R-121, R-153 | stored in `gmail-move-choosing`, copy |
| `mailcopy-two-folders-one-off` | The same message with its user label unticked | Kept in Inbox only | GM-07 | R-117, R-153 | typed at `gmail-move-choosing`, untick and copy |
| `mailcopy-retry-missing` | `drop`, then Retry | Retry APPENDs only what the stand-in lacks; nothing twice in a folder | GM-07 | R-152, R-153 | stored in `gmail-move-label-dropped`, retry |
| `mailcopy-retry-twice` | Retry pressed twice fast | One retry runs; each message once per folder | GM-07 | R-153 | stored in `gmail-move-label-dropped`, retry |
| `mailcopy-quit-mid-append` | D32 `large`, resumed, then a hard quit during an APPEND, then restart and resume | Each message once per folder; the cut message kept once, whole, or not at all | GM-07 | R-121, R-153 | stored in `gmail-move-copy-paused`, resume and quit |
| `mailcopy-64mib-exact` | D32 `oversize`: the 64 MiB message | Copied | GM-07 | R-154 | stored in `gmail-move-choosing`, copy |
| `mailcopy-64mib-over` | D32 `oversize`: the 64 MiB + 1 byte message | Counted as turned away; no APPEND logged for it; rest of Inbox copied | GM-07 | R-154 | stored in `gmail-move-choosing`, copy |
| `mailcopy-refuse-one` | `refuse-one` on one Inbox message | Counted as turned away; the rest of Inbox copied | GM-07 | R-152 | stored in `gmail-move-choosing`, copy |
| `mailcopy-refuse-retry` | Retry after `mailcopy-refuse-one` | The turned-away message is tried again; the folder shows Copied with a turned-away note, not failed; nothing kept is sent again | GM-07 | R-152, R-153 | stored in `gmail-move-choosing`, copy then retry |
| `mailcopy-no-message-id` | One message with no Message-ID, and two different messages sharing one | All three kept, each once per folder, matched by body canary | GM-07 | R-121 | stored in `gmail-move-choosing`, copy |
| `mailcopy-charset-mix` | `small`'s charset and encoding mix, 1% mislabeled, with `>From ` lines | Each kept message matches its manifest body canary and Message-ID | GM-07 | R-45, R-46, R-121 | stored in `gmail-move-choosing`, copy |
| `mailcopy-date-edges` | Messages dated 1970-01-01, 2031, `-0000`, and the Sydney DST hours | Kept with the Date header unchanged | GM-07 | R-49, R-121 | stored in `gmail-move-choosing`, copy |
| `mailcopy-zoho` | Zoho picked in place of Fastmail | IMAP copy to the provider stand-in; no file saved | GM-07 | R-108, R-155 | stored in `gmail-setup-address-set`, re-pick Zoho and copy |
| `mailcopy-mailfence` | Mailfence picked in place of Fastmail | IMAP copy to the provider stand-in; no file saved | GM-07 | R-108, R-155 | stored in `gmail-setup-address-set`, re-pick Mailfence and copy |
