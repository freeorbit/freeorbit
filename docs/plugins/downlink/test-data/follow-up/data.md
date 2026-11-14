# Downlink test data: follow up, datasets

### DS-DR-28. Reminders and complaints

Covers: DR-12, DR-13
Starts from: `downlink-gb-in-flight`, `downlink-fu-reminded-day14`, `downlink-fu-complaint-sent`, `downlink-wait-de-by-sent`, `downlink-wait-no-sent`, `downlink-ch-hand-kept`

| Field | Value |
| --- | --- |
| Seed | `4417`, small profile, `p-uk`; `p-eu`, `p-eea`, and `p-out` for the regulator rows |
| Data | Reminders to Bright Kettle (late) and Quillon Bank (part answer).<br>• Complaints about Bright Kettle, Hollin & Daughters, and Quillon Bank<br>• Regulator reference `TEST-REG-0001`<br>• Moves to `DE-BY` and to CH for `d28-move` |
| Stand-ins | Fake mail app, browser, and clipboard; regulator pages: only the shipped rows' pages (R-DR-19) |
| Markers | `DLCANARY-D28-1` and up, in reminder and complaint edits |
| Checked in | [remind.md](remind.md), [complain.md](complain.md) |

### DS-DR-29. Close and check again

Covers: DR-14, DR-15
Starts from: `downlink-gb-closed-set`, `downlink-fu-erasure-answered`, `downlink-fu-closed-full-note`

| Field | Value |
| --- | --- |
| Data | Netflix's check due today; Tamarind Outfitters' check on 2026-08-03; Ostrava Lamps given up while sent; Fjordlys' erasure closed done today for the default check date |
| Markers | `DLCANARY-D29-1` to `-20` in generated close notes; named states take `-21` and up |
| Checked in | [close.md](close.md) |

A passing run shows reminders and complaints filled from the history, nothing sent, closed requests out of the counts, and the check due only from its date.
