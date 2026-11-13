# Downlink test data: optional AI, datasets

### D32. Is the reply complete

Covers: DR-18
Starts from: `downlink-ai-off-no-model`, `downlink-ai-on-local`, `downlink-ai-on-cloud`, `downlink-ai-on-no-model`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk` |
| Data | Quillon Bank's reply, `SYNTHETIC:` text naming a copy and the purposes, with `DLCANARY-D32-1`; my details for Quillon Bank carry `DLCANARY-D32-2` to `-4`; a description of the reply with `DLCANARY-D32-5` |
| Stand-ins | The assistant stub, local and cloud, recording each prompt (R-82, R-85) |
| Shown | Kind, company, dates, status, and the pasted reply only (R-28) |
| Checked in | [reply.md](reply.md) |

### D33. My rights

Covers: DR-19
Starts from: `downlink-ai-off-no-model`, `downlink-ai-on-local`, `downlink-ai-on-cloud`, `downlink-wait-de-by-sent` and `downlink-wait-no-sent` with AI on, `downlink-ai-on-local-form-acked`, `downlink-lives-no` and `downlink-lives-ch` with AI on

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile |
| Data | The step's suggested prompts; one typed question with `DLCANARY-D33-1`; my details with `-2` to `-4`.<br>• Quillon Bank's letter as sent with `-5`<br>• The notes' `DLCANARY-SH-11` to `-15` from `downlink-gb-in-flight` |
| Checked in | [rights.md](rights.md) |

### D34. Reword a letter

Covers: DR-20
Starts from: `downlink-ai-off-no-model`, `downlink-ai-on-drafted`, `downlink-ai-on-local-edited`, `downlink-ai-on-no-model`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile |
| Data | Bright Kettle's access letter; stub answers that keep everything, drop the kind, the article, or the due date, or change a placeholder |
| Markers | `DLCANARY-D34-1` to `-3` in my details in `downlink-ai-on-drafted`, `-4` to `-20` in requests to the stub; named states take `-21` and up |
| Checked in | [reword.md](reword.md) |
