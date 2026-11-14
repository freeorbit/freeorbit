# Downlink test data: wait, datasets

### DS-DR-25. Due dates

Covers: DR-09
Starts from: `downlink-ask-four-drafted`, `downlink-gb-in-flight`, `downlink-wait-larkspur-sent`, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-large-mix`, `downlink-wait-form-acked`, `downlink-wait-past-limit`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile; large for load |
| Data | The requests at the late edge, Moss & Pike in five states.<br>• Untouched, refused, waiting on my ID, answered in full, and closed<br>• One post letter with and without an arrival date<br>• The edge days are the `request-date` classes in [formats.md](../formats.md#input-classes) |
| Manifest | Both readings of each due date, and the one the shipped row picks (R-DR-47) |
| Checked in | [due.md](checks.md), [formats.md](../formats.md#input-classes) |

### DS-DR-26. What happened

Covers: DR-10
Starts from: `downlink-gb-in-flight`, `downlink-medium-mix`, `downlink-wait-form-acked`, `downlink-wait-past-limit`

| Field | Value |
| --- | --- |
| Data | Quillon Bank answered in part, with two of six items ticked; Moss & Pike's part answer undone; Hollin & Daughters refused with a `SYNTHETIC:` reason; reference `TEST-REF-QB-01` |
| Markers | `DLCANARY-D26-1` to `-20`, one per event note, in date order (R-DR-74); named states take `-21` and up |
| Checked in | [events.md](checks.md) |

### DS-DR-27. Proof of who I am

Covers: DR-11
Starts from: `downlink-wait-proof-asked`, `downlink-wait-proof-pushback`

| Field | Value |
| --- | --- |
| Data | Bright Kettle asks for ID on 2026-04-27; proof is sent on 2026-05-04; a pushback reply follows a too-wide ask |
| Markers | `DLCANARY-D27-1` to `-9`, and a dropped file named `DLCANARY-D27-9.png` |
| Never | No ID number and no image of an ID (R-DR-03) |
| Checked in | [proof.md](checks.md) |

## Journey states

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
