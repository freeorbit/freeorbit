# Downlink test data: wait, datasets

### D25. Due dates

Covers: DR-09
Starts from: `downlink-ask-four-drafted`, `downlink-gb-in-flight`, `downlink-wait-larkspur-sent`, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-large-mix`, `downlink-wait-form-acked`, `downlink-wait-past-limit`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile; large for load |
| Data | The requests at the late edge, Moss & Pike in five states.<br>• Untouched, refused, waiting on my ID, answered in full, and closed<br>• One post letter with and without an arrival date<br>• The edge days are the `request-date` classes in [formats.md](../formats.md#input-classes) |
| Manifest | Both readings of each due date, and the one the shipped row picks (R-47) |
| Checked in | [due.md](due.md), [formats.md](../formats.md#input-classes) |

### D26. What happened

Covers: DR-10
Starts from: `downlink-gb-in-flight`, `downlink-medium-mix`, `downlink-wait-form-acked`, `downlink-wait-past-limit`

| Field | Value |
| --- | --- |
| Data | Quillon Bank answered in part, with two of six items ticked; Moss & Pike's part answer undone; Hollin & Daughters refused with a `SYNTHETIC:` reason; reference `TEST-REF-QB-01` |
| Markers | `DLCANARY-D26-1` to `-20`, one per event note, in date order (R-74); named states take `-21` and up |
| Checked in | [events.md](events.md) |

### D27. Proof of who I am

Covers: DR-11
Starts from: `downlink-wait-proof-asked`, `downlink-wait-proof-pushback`

| Field | Value |
| --- | --- |
| Data | Bright Kettle asks for ID on 2026-04-27; proof is sent on 2026-05-04; a pushback reply follows a too-wide ask |
| Markers | `DLCANARY-D27-1` to `-9`, and a dropped file named `DLCANARY-D27-9.png` |
| Never | No ID number and no image of an ID (R-03) |
| Checked in | [proof.md](proof.md) |
