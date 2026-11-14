# Downlink test data: checks

DR-06 has no Risk line, so it has checks and no edge-case fixtures. Data: DS-DR-23.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-03 | Correction asks what is wrong and what it should say; `SYNTHETIC: DLCANARY-D23-1` lands in the letter | DR-06 | R-DR-04, R-DR-15 | |
| C-DR-05 | Access and erasure chosen together make one letter that names both | DR-06 | R-DR-25, R-DR-67 | |
| C-DR-06 | A second access to Quillon Bank in `downlink-gb-in-flight` waits, since its access is open | DR-06 | R-DR-36, R-DR-71 | |
| C-DR-08 | An erasure to Quillon Bank while its access is open is a request of its own | DR-06 | R-DR-36 | |

## Checks

*Ask, the letter.*

DR-07 is high risk (privacy). Data: DS-DR-23.

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-12 | In `downlink-ask-details-kept`, Bright Kettle's next letter is filled in; Larkspur Rail's offers the details and stays blank until I pick | DR-07 | R-DR-68 | |
| C-DR-13 | In `downlink-ask-hand-edited`, Use the template gives the shipped template back, without `DLCANARY-D23-8` | DR-07 | R-DR-15, R-DR-67 | |
| C-DR-17 | A 20,000-character letter (`letter-text` Very long) opens | DR-07 | R-DR-50 | |
| C-DR-21 | The help says why each detail is asked for, and that no reason is needed | DR-07 | | walk |

*Ask, send it myself.*

DR-08 is high risk (irreversible). Data: DS-DR-24. The plugin sends nothing (R-DR-06).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-22 | Only each company's ways show: email for Bright Kettle, form for Larkspur Rail, post for Hollin & Daughters, all three for Quillon Bank | DR-08 | R-DR-59 | |
| C-DR-29 | The help says to keep the reply or receipt, and to note a reference | DR-08 | | walk |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `my-details` | Any script | Each `sh-names` variant: NFC and NFD accents, non-Latin, right-to-left | Kept and shown as typed; NFD not folded; right-to-left text keeps its own run | DR-07 | R-DR-11, R-DR-50 |
| `my-details` | Blank only | Empty; spaces; a tab; U+00A0; U+3000 | Counts as blank; the letter names it; I can go on | DR-07 | R-DR-128 |
| `my-details` | Very long | An account of 5,000 characters | Kept whole; the letter opens | DR-07 | R-DR-50 |
| `my-details` | Markup and links | A reference with `<b>`, a U+202E bidi override, and a `javascript:` link | Plain text in the letter and the draft | DR-07 | R-DR-58 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d23-not-picked` | Larkspur Rail's letter with each detail picked, or none | Only a picked detail lands; an unpicked one reaches neither the letter nor a draft | DR-07 | R-DR-68 | stored in `downlink-ask-details-kept`, open draft |
| `d23-moved-twice` | From `DE-BY`: back to GB, or on to `CH`; Larkspur Rail's letter edited with `DLCANARY-D23-5`, the others unedited | Unedited unsent letters end on UK GDPR.<br>• Under `CH` they become kept by hand, with no due date<br>• The edited one keeps its text and canary, with a note to check it<br>• Under `CH` it also becomes kept by hand<br>• Bright Kettle's sent letter never changes | DR-02, DR-07 | R-DR-88 | stored in `downlink-ask-moved-de-by`, change where I live |
| `d24-after-event` | Moss & Pike's sent date corrected to 2026-04-19, 2026-04-22, and 2026-04-23 | The first two kept; 2026-04-23, after the acknowledgement, refused with the reason | DR-08, DR-10 | R-DR-34 | typed at `downlink-gb-in-flight`, correct sent date |
| `d24-twice` | Mark sent twice, or quit between the dialog and its save | One sent event; after a restart, sent or not sent, never half | DR-08 | R-DR-22 | stored in `downlink-ask-four-drafted`, mark sent |
