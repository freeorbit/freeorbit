# Downlink test data: optional AI, datasets

### DS-DR-32. Is the reply complete

Covers: DR-18
Starts from: `downlink-ai-off-no-model`, `downlink-ai-on-local`, `downlink-ai-on-cloud`, `downlink-ai-on-no-model`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk` |
| Data | Quillon Bank's reply, `SYNTHETIC:` text naming a copy and the purposes, with `DLCANARY-D32-1`; my details for Quillon Bank carry `DLCANARY-D32-2` to `-4`; a description of the reply with `DLCANARY-D32-5` |
| Stand-ins | The assistant stub, local and cloud, recording each prompt (R-DR-82, R-DR-85) |
| Shown | Kind, company, dates, status, and the pasted reply only (R-DR-28) |
| Checked in | [reply.md](checks.md) |

### DS-DR-33. My rights

Covers: DR-19
Starts from: `downlink-ai-off-no-model`, `downlink-ai-on-local`, `downlink-ai-on-cloud`, `downlink-wait-de-by-sent` and `downlink-wait-no-sent` with AI on, `downlink-ai-on-local-form-acked`, `downlink-lives-no` and `downlink-lives-ch` with AI on

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile |
| Data | The step's suggested prompts; one typed question with `DLCANARY-D33-1`; my details with `-2` to `-4`.<br>• Quillon Bank's letter as sent with `-5`<br>• The notes' `DLCANARY-SH-11` to `-15` from `downlink-gb-in-flight` |
| Checked in | [rights.md](checks.md) |

### DS-DR-34. Reword a letter

Covers: DR-20
Starts from: `downlink-ai-off-no-model`, `downlink-ai-on-drafted`, `downlink-ai-on-local-edited`, `downlink-ai-on-no-model`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile |
| Data | Bright Kettle's access letter; stub answers that keep everything, drop the kind, the article, or the due date, or change a placeholder |
| Markers | `DLCANARY-D34-1` to `-3` in my details in `downlink-ai-on-drafted`, `-4` to `-20` in requests to the stub; named states take `-21` and up |
| Checked in | [reword.md](checks.md) |

## Journey states

On today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-ai-off-no-model` | From `downlink-gb-in-flight`: AI off in app settings, and no model downloaded |
| `downlink-ai-on-local` | From `downlink-gb-in-flight`: AI on, with a local model played by the stub |
| `downlink-ai-on-cloud` | From `downlink-gb-in-flight`: AI on, with a cloud model chosen, played by a local stub |
| `downlink-ai-on-drafted` | From `downlink-ask-four-drafted`: AI on, local stub. Bright Kettle's details read `Rhea Marlow DLCANARY-D34-1`, `rhea.marlow+DLCANARY-D34-2@example.com`, and `TEST-REF-DLCANARY-D34-3` |
| `downlink-ai-on-local-edited` | From `downlink-ask-four-drafted`: AI on, local stub. Bright Kettle's letter as in `downlink-ask-hand-edited`:<br>• Rhea's plain details, reference `TEST-RM-0417`, with no canary<br>• a copy and a correction of `SYNTHETIC: DLCANARY-D34-21`<br>• a hand edit carrying `DLCANARY-D34-22`; not sent |
| `downlink-ai-on-local-form-acked` | From `downlink-wait-form-acked`: AI on, the local model played by the stub:<br>• Larkspur Rail's details are Rhea's plain ones, reference `TEST-RM-0417`, with no canary |
| `downlink-ai-on-no-model` | From `downlink-gb-in-flight`: AI on in app settings, no model downloaded:<br>• Quillon Bank answered in part, as there<br>• Netflix picked, with an access letter drafted with Rhea's details, not sent<br>• Is it complete? and Reword show, as with a model |
