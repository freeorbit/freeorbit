# App test data: tool lines

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-80 | Lines are plain words with what each sends and how often; no tool or server named | APP-33 | R-35 | |
| C-81 | Lines show before install; a line an update adds starts as Ask each time, plugin on | APP-33, APP-05 | R-53 | |
| C-82 | Each line offers Ask each time, Allow, Off; Ask each time until changed; per plugin, after a restart too | APP-33 | R-17 | |
| C-83 | The matching tool is shown; two that fit, I pick; none, the line says so | APP-33 | | |
| C-84 | Ask each time shows the exact text and server first; No sends nothing | APP-33 | R-50 | |
| C-85 | Off, or no fit: the buttons that need it say so; the plugin works | APP-33 | | |
| C-86 | A fixed step makes no more calls than its line says, whatever a page's text asks | APP-33 | R-20 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| tl-01 | GM-29's chain, Search the web then Read a web page, at Ask each time: yes, then no | Only the first call is in the log; the second asks once its text is known | APP-33 | R-50 | stored in `app-tools-two`, run |
| tl-02 | A second server that also fits a matched line is added | The line asks me to pick before the next send | APP-33 | | stored in `app-tools-two`, add |
