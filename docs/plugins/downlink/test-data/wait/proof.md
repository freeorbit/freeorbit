# Downlink test data: wait, proof of who I am

DR-11 is high risk (privacy). Data: D27.

| Check | Stories | Rules |
| --- | --- | --- |
| Waiting on my ID, dated 2026-04-27: the deadline pauses, the request says so, and it shows no days left | DR-11 | R-73 |
| The plugin lists reasonable proof: a reply from the address I use, or logging in; it says a passport is rarely needed online | DR-11 | |
| Proof sent on 2026-05-04: a whole new period from 2026-05-04, by the shipped rule. The status goes back to the one it had before the ID ask | DR-11 | R-25, R-73 |
| The pushback reply is mine to send; marking it sent adds it to the history with its date, and the pause stays | DR-11 | R-06, R-18 |
| A paused request is not late, even with today moved to 2026-06-30 | DR-09, DR-11 | R-72 |
| No control asks for, stores, or attaches an ID document | DR-11 | R-03, R-75 |
| The help says what an ID check does to the deadline, and what to do if it asks too much | DR-11 | |
| The step finishes with AI off and no model | DR-11 | R-29 |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d27-pause-day` | ID asked on the sent day, on the due day, and after the due day | In each case a whole new period from the proof date, as in the manifest | DR-11 | R-73 | typed at `downlink-one-sent-gb`, record ID asked |
| `d27-proof-same-day` | Proof sent the day it was asked | The deadline starts again that day | DR-11 | R-73 | typed at `downlink-wait-proof-asked`, mark proof sent |
| `d27-proof-dates` | Proof dated before the ask, or after today | Refused with the reason | DR-11 | R-73 | typed at `downlink-wait-proof-asked`, mark proof sent |
| `d27-twice` | A second ID ask after proof | Pauses again; the history shows both pauses | DR-11 | R-73 | typed at `downlink-wait-proof-asked`, record ID asked |
| `d27-after-extension` | ID asked on Larkspur Rail after its extension | The 2026-06-02 extension is dropped; after proof, a whole new period, and no extension note decides late | DR-09, DR-11 | R-73 | typed at `downlink-gb-in-flight`, record ID asked |
| `d27-drop-file` | A file named `DLCANARY-D27-9.png` dropped on the request | Nothing kept; the scan finds the name nowhere | DR-11 | R-08, R-75 | typed at `downlink-wait-proof-pushback`, drop a file |
| `d27-scan` | After each fixture above | No file in plugin storage, logs, or temp; notes kept only as notes | DR-11 | R-08, R-75 | stored in `downlink-wait-proof-pushback`, scan |
