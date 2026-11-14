# Downlink test data: prepare datasets

### DS-DR-19. Where you live

Covers: DR-02
Starts from: `downlink-fresh`, `downlink-de-by-sent`, `downlink-lives-ch`, `downlink-where-mixed-letters`, `downlink-medium-mix`

| | |
| --- | --- |
| Seed and size | `4417`, empty and small |
| Data | The 31 covered countries (27 EU, IS, LI, NO, and GB), the 16 German states, and CH and US as uncovered countries, all from the shipped law rows |
| Markers | `DLCANARY-D19-n` in each letter as sent, and `DLCANARY-D19-2` in the edited unsent letter |
| Checked in | [where.md](where.md) |

It shows each country's law and regulator as shipped. It also shows that a request already sent keeps what it was sent under when where I live changes.

### DS-DR-20. The company list

Covers: DR-03
Starts from: `downlink-lives-gb`, `downlink-lives-de-by`, `downlink-four-not-sent`, `downlink-list-v2-arrived`

| | |
| --- | --- |
| Seed and size | `4417`, small and medium |
| Data | List v1 and v2 from [../shared/companies.md](../shared/companies.md) |
| Checked in | [list.md](list.md) |

### DS-DR-21. A company typed by hand

Covers: DR-04
Starts from: `downlink-four-not-sent`, `downlink-hand-sent`

| | |
| --- | --- |
| Seed and size | `4417`, small |
| Data | `h-moss`, the `sh-names` variants, and the `company-name` classes.<br>• The `typed-text`, `email-address`, and `form-url` classes it relies on<br>• Fixtures pr-12 to pr-14 |
| Markers | `DLCANARY-D21-n` in each typed field, and in the letter as sent |
| Checked in | [by-hand.md](by-hand.md), [by-hand-match.md](by-hand-match.md) |

## Journey states

Each state is on today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-de-by-sent` | From `downlink-lives-de-by`: an access request to Bücherwurm sent by email on 2026-04-20 under GDPR, due as the shipped row gives, and a Not sent access request to Bright Kettle |
| `downlink-list-v2-arrived` | From `downlink-one-sent-gb`, with Ostrava Lamps also picked and Not sent. List v2 then loaded in place of v1 |
| `downlink-hand-sent` | From `downlink-four-not-sent`: an access request to Moss & Pike sent by email on 2026-04-20, with its letter as sent carrying `DLCANARY-D21-1` |
| `downlink-where-mixed-letters` | From `downlink-one-sent-gb`: Larkspur Rail's access letter drafted and unedited, and Hollin & Daughters' access letter edited, holding `DLCANARY-D19-2` |
