# Downlink test data: prepare

Flows: Prepare
Covers: DR-02, DR-03, DR-04

The Prepare flow's branch from Uplink, with its matching and needs-a-contact path, is drawn in [../hand-over/](hand-over.md). DR-02 (evidence) and DR-04 (outside input) are high risk. DR-04's typed fields have input classes, the formats' in [../formats.md](formats.md). Both have edge-case fixtures for what only the flow shows. DR-03 is low.

## Rules

Prepare relies on these core and format rules: R-DR-07, R-DR-08, R-DR-11, R-DR-17, R-DR-22, R-DR-23, R-DR-24, R-DR-25, R-DR-27, R-DR-29, R-DR-32, R-DR-33, R-DR-34, R-DR-35, R-DR-42, R-DR-43, R-DR-44, R-DR-45, R-DR-49, R-DR-50, R-DR-51, R-DR-53, R-DR-54, R-DR-58, R-DR-59, R-DR-60, R-DR-63, and R-DR-110.

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-DR-64 | State | craft | A where-I-live change fixture records each sent request's law, regulator, due date, and letter as sent before and after the change | DR-02 | 2026-11-14 |
| R-DR-86 | State | product | Where I live is saved only when whole: DE needs a state, and a change that is cut off leaves the earlier value | DR-02 | 2026-11-14 |

## Datasets

### DS-DR-19. Where you live

Covers: DR-02
Starts from: `downlink-fresh`, `downlink-de-by-sent`, `downlink-lives-ch`, `downlink-where-mixed-letters`, `downlink-medium-mix`

| | |
| --- | --- |
| Seed and size | `4417`, empty and small |
| Data | The 31 covered countries (27 EU, IS, LI, NO, and GB), the 16 German states, and CH and US as uncovered countries, all from the shipped law rows |
| Markers | `DLCANARY-D19-n` in each letter as sent, and `DLCANARY-D19-2` in the edited unsent letter |
| Checked in | [where](#input-classes) |

It shows each country's law and regulator as shipped. It also shows that a request already sent keeps what it was sent under when where I live changes.

### DS-DR-20. The company list

Covers: DR-03
Starts from: `downlink-lives-gb`, `downlink-lives-de-by`, `downlink-four-not-sent`, `downlink-list-v2-arrived`

| | |
| --- | --- |
| Seed and size | `4417`, small and medium |
| Data | List v1 and v2 from [../shared/companies.md](shared/companies.md) |
| Checked in | [list](#input-classes) |

### DS-DR-21. A company typed by hand

Covers: DR-04
Starts from: `downlink-four-not-sent`, `downlink-hand-sent`

| | |
| --- | --- |
| Seed and size | `4417`, small |
| Data | `h-moss`, the `sh-names` variants, and the `company-name` classes.<br>• The `typed-text`, `email-address`, and `form-url` classes it relies on<br>• Fixtures pr-12 to pr-14 |
| Markers | `DLCANARY-D21-n` in each typed field, and in the letter as sent |
| Checked in | [by-hand](#input-classes), [by-hand-match](#input-classes) |

## Input classes

Each is typed at `downlink-four-not-sent`, where Moss & Pike is on my list, then saved.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `company-name` | At and past the limit | 200 code points; 201; 10,000, mixing right-to-left text, emoji, and combining marks | 200 is kept; longer stops at 200, with a message; counted in code points | DR-04 | R-DR-50 |
| `company-name` | Same as one on my list | `MOSS & PIKE`; two spaces + `Moss & Pike` + a tab; U+00A0 + `Moss & Pike` + U+3000; `Kühn Ệlan Ñ` in NFD, after adding it in NFC | Opens that company; adds no second row | DR-04 | R-DR-53, R-DR-54, R-DR-63 |
| `company-name` | Matches a list entry not on my list | `quillon bank` with `privacy@quillon-own.test`; `Bücherwurm` in NFD against the NFC entry | Uses the list entry and says so, with the contact I typed | DR-04 | R-DR-17, R-DR-53, R-DR-54 |
| `company-name` | Not the same name | `Moss  & Pike`, with a double space inside; `Moss & Pike` + U+FEFF | Added as a new company | DR-04 | R-DR-54, R-DR-63 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pr-15 | Move: GB to `DE-BY`, to NO, to CH, and to `DE-BY` then back to GB. Start: `downlink-where-mixed-letters`, and `downlink-medium-mix` with its unsent letters part edited. Pairwise | After each move:<br>• each sent request keeps its law, regulator, and due date, and says so<br>• Bright Kettle stays UK GDPR, the ICO, 2026-05-20<br>• each letter as sent is the same, byte for byte<br>• at medium, every sent request matches its manifest row from before<br>• unedited unsent letters are redrafted under the new law<br>• in CH they become kept by hand, with no due date<br>• edited ones keep my text and canary, with a note to check it<br>• back in GB, "Use the template" gives the GB template | DR-02, DR-07 | R-DR-24, R-DR-34, R-DR-64, R-DR-88 | stored in `downlink-where-mixed-letters` or `downlink-medium-mix`, change where I live |
| pr-17 | DE picked with no state, then quit; and Save pressed twice | Where I live stays GB, never DE without a state. One change, none applied twice | DR-02 | R-DR-86 | typed at `downlink-where-mixed-letters`, Save |
| pr-18 | After a move to `DE-BY`, Bright Kettle's sent date corrected to 2026-04-18, at 23:30 and at 00:30 local | It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged | DR-02, DR-08 | R-DR-60, R-DR-64 | date at `downlink-where-mixed-letters`, correct sent date |
| pr-12 | Save pressed twice quickly, and the app quit between Save and the row showing | One row at most. After a restart there is a whole row or none | DR-04 | R-DR-22 | typed at `downlink-four-not-sent`, Save |
| pr-13 | Email changed after send, with a canary in the old and the new value | The sent request keeps the old address. Its letter as sent still holds the old value and `DLCANARY-D21-1`, byte for byte | DR-04 | R-DR-34 | stored in `downlink-hand-sent`, Edit |
| pr-14 | Removing Moss & Pike, with a canary in every field and in its request | It asks first, naming the request. Afterwards no canary from it is on disk | DR-04, DR-17 | R-DR-08, R-DR-35 | stored in `downlink-hand-sent`, Remove |

## Journey states

Each state is on today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-de-by-sent` | From `downlink-lives-de-by`: an access request to Bücherwurm sent by email on 2026-04-20 under GDPR, due as the shipped row gives, and a Not sent access request to Bright Kettle |
| `downlink-list-v2-arrived` | From `downlink-one-sent-gb`, with Ostrava Lamps also picked and Not sent. List v2 then loaded in place of v1 |
| `downlink-hand-sent` | From `downlink-four-not-sent`: an access request to Moss & Pike sent by email on 2026-04-20, with its letter as sent carrying `DLCANARY-D21-1` |
| `downlink-where-mixed-letters` | From `downlink-one-sent-gb`: Larkspur Rail's access letter drafted and unedited, and Hollin & Daughters' access letter edited, holding `DLCANARY-D19-2` |

## Gaps

No open gaps: the 2026-11-14 refresh's questions are answered in the stories (D-GM-104 or D-DR-051 to D-DR-054).
