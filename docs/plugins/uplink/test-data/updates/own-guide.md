# Guided account updates: own guides

GM-31 is low risk (Ken, 2026-11-13), so it gets checks only. Starts from `gmail-updates-fresh`, `gmail-updates-own-guides`, or `gmail-updates-catalog-v2`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| S1 Change email edited as sections (paragraph and steps, link buttons) shows as mine; other tabs are unchanged | GM-31 | |
| Save, Clear, Cancel, and "Use our guide" act only on the tab on screen | GM-31 | |
| Pasting a note replaces the sections; going back to sections replaces the note | GM-31 | |
| A link typed as `netflix.com/help` saves with `https://`; `mailto:` and `ftp:` say "Use a web address" and Save waits | GM-31 | R-56 |
| Save drops blank sections and buttons; an all-blank Save works as Clear | GM-31 | |
| On S4, sections, then Clear, show "no guide yet" again | GM-31 | |
| Added-task names drop edge blanks; empty, blank-only (U+3000), and case twins of a tab add nothing; rename follows the same rules | GM-31 | R-71 |
| Removing an added task asks first; our four tabs offer no rename or remove | GM-31 | |
| "Close loyalty card" is never suggested, and the v2 update leaves it as it was | GM-31, GM-34 | R-70 |
| S2's proposal sources show as the first version's sources and can be removed, not added; S11's hand-written note has none | GM-31 | |
| In `gmail-updates-catalog-v2`, View shows ours read-only with Back to yours; the note outlasts Cancel and goes on Use our guide or Save | GM-31 | R-70 |
| A 200 KB note in every persona script saves and reloads whole | GM-31 | R-71 |
| Own-guide canaries reach no stand-in log | GM-31 | R-26, R-32 |
| Own guides and added tasks survive pause, restart, and the v2 update | GM-31 | R-72 |
| In the app, catalog-v2's S1 Change email shows mine with "Our guide was updated", View, and Use our guide; View shows the shipped guide read-only, and Back to yours returns | GM-31 | R-89, R-90 |
| An own guide saved over our guide as it still is shows no note | GM-31, GM-39 | |
