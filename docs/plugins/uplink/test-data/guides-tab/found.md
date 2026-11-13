# Guides tab: a found guide

GM-38 is high risk (outside input). Starts from `gmail-gtab-ran`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| S4's tab shows "Found by the assistant on 13 Nov 2026. Not checked yet.", with sources and checked date | GM-38 | R-67 |
| Mark checked changes the mark to "checked by you on" today | GM-38 | |
| Edit then Save makes mine, with the first version's sources; the found copy goes; a later check sends no own-guide canary | GM-38 | R-26 |
| Discard asks, then removes | GM-38 | |
| With ours and found, the switch opens on Found while found is newer, on Ours on the same day, by the `checked-date` classes | GM-38 | R-84 |
| Where mine exists, mine shows first, and the switch reads Mine, Ours, Found | GM-38 | |
| Export holds the found guide with its mark | GM-38, GM-27 | R-23 |
| After the v2 update, S4 keeps its found guide and shows "Our guide was updated" | GM-38 | R-70 |
| In `gmail-gtab-ai-off`, found guides, marks, the switch, Mark checked, Edit, Discard, and flag remain | GM-38 | R-27 |
| No found guide sets a status; its suggestion follows GM-34 | GM-38, GM-34 | |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `found-guide` | Markup and hidden marks | HTML, `<script>`, Markdown, U+202E, zero-width marks in sections | Shown as text; nothing runs | GM-38 | |
| `found-guide` | Long | 300 sections at 262,144 bytes; one byte past; 1 MB | At the limit: shown whole and editable; past it: refused when read back | GM-38 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `fguide-close` | App closed with the Discard ask open, or mid-edit | After a restart the found guide is still there, and there is no mine | GM-38 | R-72 | stored in `gmail-gtab-ran`, Discard or Edit on S4 |
