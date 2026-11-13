# Downlink test data: optional AI, journey states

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
