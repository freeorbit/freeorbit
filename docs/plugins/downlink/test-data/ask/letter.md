# Downlink test data: ask, the letter

DR-07 is high risk (privacy). Data: D23.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-10 | Bright Kettle's letter is the shipped UK GDPR access template, with the company, 2026-05-14, and the due date filled in | DR-07 | R-25, R-67 | |
| C-11 | It asks for my name and the address I use with them; a reference is optional, and the hint says to add only what they already hold | DR-07 | R-10, R-14 | |
| C-12 | In `downlink-ask-details-kept`, Bright Kettle's next letter is filled in; Larkspur Rail's offers the details and stays blank until I pick | DR-07 | R-68 | |
| C-13 | In `downlink-ask-hand-edited`, Use the template gives the shipped template back, without `DLCANARY-D23-8` | DR-07 | R-15, R-67 | |
| C-14 | A detail in the `my-details` Blank only class is named, and I can still go on | DR-07 | R-128 | |
| C-15 | Bright Kettle's letter with `[your name]` left in it names that blank before copy, draft, and form, for each `letter-text` bracket class | DR-07 | R-90 | |
| C-16 | After a template blank is named, I can still go on to copy, draft, or form | DR-07 | R-90 | |
| C-17 | A 20,000-character letter (`letter-text` Very long) opens | DR-07 | R-50 | |
| C-18 | Details in each `my-details` class land in the letter and the draft as their rows say | DR-07 | R-11, R-50, R-58 | |
| C-19 | In `downlink-ask-moved-de-by`, unsent letters are redrafted under GDPR with the `DE-BY` rows.<br>• Bright Kettle's sent letter keeps UK GDPR and its due date, and says so<br>• Larkspur Rail's edited letter keeps its text and `DLCANARY-D23-5`<br>• It gets a note to check it | DR-02, DR-07 | R-25, R-34 | |
| C-20 | In `downlink-ch-hand-kept`, Moss & Pike gets a plain letter and a reminder, and no complaint | DR-07 | R-25 | |
| C-21 | The help says why each detail is asked for, and that no reason is needed | DR-07 | | walk |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `my-details` | Any script | Each `sh-names` variant: NFC and NFD accents, non-Latin, right-to-left | Kept and shown as typed; NFD not folded; right-to-left text keeps its own run | DR-07 | R-11, R-50 |
| `my-details` | Blank only | Empty; spaces; a tab; U+00A0; U+3000 | Counts as blank; the letter names it; I can go on | DR-07 | R-128 |
| `my-details` | Very long | An account of 5,000 characters | Kept whole; the letter opens | DR-07 | R-50 |
| `my-details` | Markup and links | A reference with `<b>`, a U+202E bidi override, and a `javascript:` link | Plain text in the letter and the draft | DR-07 | R-58 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d23-not-picked` | Larkspur Rail's letter with each detail picked, or none | Only a picked detail lands; an unpicked one reaches neither the letter nor a draft | DR-07 | R-68 | stored in `downlink-ask-details-kept`, open draft |
| `d23-moved-twice` | From `DE-BY`: back to GB, or on to `CH`; Larkspur Rail's letter edited with `DLCANARY-D23-5`, the others unedited | Unedited unsent letters end on UK GDPR.<br>• Under `CH` they become kept by hand, with no due date<br>• The edited one keeps its text and canary, with a note to check it<br>• Under `CH` it also becomes kept by hand<br>• Bright Kettle's sent letter never changes | DR-02, DR-07 | R-88 | stored in `downlink-ask-moved-de-by`, change where I live |
