# Downlink test data: wait, journey states

On today `2026-05-14`, `Europe/Berlin`.

| State | What is already done |
| --- | --- |
| `downlink-wait-larkspur-sent` | From `downlink-ask-four-drafted`: Larkspur Rail's access sent by form on 2026-03-02, due 2026-04-02, nothing since, so late |
| `downlink-wait-proof-asked` | From `downlink-one-sent-gb`: Bright Kettle asked for ID on 2026-04-27, recorded that day. The deadline is paused |
| `downlink-wait-proof-pushback` | From `downlink-wait-proof-asked`: the ask noted as `SYNTHETIC: asked for a passport scan DLCANARY-D27-1`; the reply saying it goes too far is drafted, not sent |
| `downlink-wait-de-by-sent` | From `downlink-lives-de-by`: Bücherwurm picked; access sent by email on 2026-04-20 |
| `downlink-wait-no-sent` | From `downlink-lives-no`: Fjordlys picked; access sent by email on 2026-04-20 |
| `downlink-wait-form-acked` | From `downlink-ask-four-drafted`: Larkspur Rail's access and erasure letter, with Rhea's details:<br>• sent by form 2026-04-28, due 2026-05-28, 14 days left<br>• acknowledged 2026-04-30 with `TEST-REF-LR-01`, note `DLCANARY-D26-21`<br>• the start for recording extended and correcting dates |
| `downlink-wait-past-limit` | From `downlink-wait-form-acked`: on 2026-05-12 the company claimed more time, to 2026-08-28:<br>• note `DLCANARY-D26-22`<br>• due is the law's limit, 2026-07-28, 75 days left<br>• the company's date shows as a note that the law allows less |
