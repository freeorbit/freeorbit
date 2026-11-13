# Downlink test data: ask, the letter

DR-07 is high risk (privacy). Data: D23.

| Check | Stories | Rules |
| --- | --- | --- |
| Bright Kettle's letter is the shipped UK GDPR access template, with the company, 2026-05-14, and the due date filled in | DR-07 | R-25, R-67 |
| It asks for my name and the address I use with them; a reference is optional, and the hint says to add only what they already hold | DR-07 | R-10, R-14 |
| In `downlink-ask-details-kept`, Bright Kettle's next letter is filled in; Larkspur Rail's offers the details and stays blank until I pick | DR-07 | R-68 |
| An edit carrying a canary, then Use the template, gives the template back without the canary | DR-07 | R-15, R-67 |
| A blank left empty is named, and I can still go on | DR-07 | |
| Bright Kettle's letter with `[your name]` left in it names that blank before copy, draft, and form, and I can still go on | DR-07 | R-90 |
| In `downlink-ask-moved-de-by`, unsent letters are redrafted under GDPR with the `DE-BY` rows; Bright Kettle's sent letter keeps UK GDPR and its due date, and says so | DR-02, DR-07 | R-25, R-34 |
| In `downlink-ch-hand-kept`, Moss & Pike gets a plain letter and a reminder, and no complaint | DR-07 | R-25 |
| The help says why each detail is asked for, and that no reason is needed | DR-07 | |
| The step finishes with AI off and no model | DR-07 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d23-names` | My name, each `sh-names` variant | Kept and shown as typed; NFD not folded; right-to-left text stays in its own run | DR-07 | R-11, R-50 | typed at `downlink-ask-details-kept`, fill details |
| `d23-blank` | Name of spaces, a tab, or a no-break space | Counts as blank; the letter names the blank | DR-07 | R-54 | typed at `downlink-ask-details-kept`, fill details |
| `d23-huge` | Account of 5,000 characters; an edit to 20,000 characters | Kept whole; the letter opens | DR-07 | R-50 | typed at `downlink-ask-details-kept`, edit letter |
| `d23-markup` | Reference with markup, bidi controls, and a `javascript:` link | Plain text in the letter and in the draft | DR-07 | R-58 | typed at `downlink-ask-details-kept`, fill details |
| `d23-not-picked` | Larkspur Rail's letter with each detail picked, or none | Only a picked detail lands; an unpicked one reaches neither the letter nor a draft | DR-07 | R-68 | stored in `downlink-ask-details-kept`, open draft |
| `d23-moved-twice` | GB to `DE-BY` and back, before sending | Unsent letters end on UK GDPR; the sent one never changes; the `DLCANARY-D23-5` edit as G-21 answers | DR-02, DR-07 | R-34 | stored in `downlink-ask-moved-de-by`, change where I live |
| `d23-bracket` | Bracket text in the letter:<br>• a template blank left in, and one at the end of a 20,000-character edit<br>• a hand-typed `[customer number]`, `[sic]`, and `[1]`<br>• full-width `［your name］` and an unclosed `[your name` | Each template blank left in is named before copy, draft, or form; other brackets are left alone | DR-07 | R-90, R-50 | stored in `downlink-ask-details-kept`, copy letter |
