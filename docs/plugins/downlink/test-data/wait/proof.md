# Downlink test data: wait, proof of who I am

DR-11 is high risk (privacy). Data: D27. The ask and proof dates are the `event-date` classes in [events.md](events.md). Not late while paused is `d25-late-edge` in [due.md](due.md).

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-185 | Waiting on my ID, dated 2026-04-27: the deadline pauses, the request says so, and it shows no days left | DR-11 | R-73 | |
| C-186 | The plugin lists reasonable proof: a reply from the address I use, or logging in; it says a passport is rarely needed online | DR-11 | | |
| C-187 | Proof sent on 2026-05-04: a whole new period from 2026-05-04, by the shipped rule. The status goes back to the one it had before the ID ask | DR-11 | R-25, R-73, R-102 | |
| C-188 | The pushback reply is mine to send; marking it sent adds it to the history with its date, and the pause stays | DR-11 | R-06, R-18 | |
| C-189 | No control asks for, stores, or attaches an ID document | DR-11 | R-03, R-75 | |
| C-190 | After each fixture here and each proof `event-date` class, no file is in plugin storage, logs, or temp; notes are kept only as notes | DR-11 | R-08, R-75 | |
| C-191 | The help says what an ID check does to the deadline, and what to do if it asks too much | DR-11 | | walk |

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `d27-pause-order` | Before the ID ask: nothing, Larkspur Rail's extension to 2026-06-02, or an earlier ask and proof; status before the ask: sent, acknowledged, or extended, pairwise | After proof, a whole new period from the proof date.<br>• An earlier extension is dropped, and no extension note decides late<br>• The history shows each pause<br>• The status goes back to the one before this ask<br>• An extended one goes back to extended, with the new period's due date | DR-09, DR-11 | R-73, R-102 | typed at `downlink-gb-in-flight`, record ID asked, then proof sent |
| `d27-drop-file` | A file named `DLCANARY-D27-9.png` dropped on the request | Nothing is kept; the scan finds the name nowhere | DR-11 | R-08, R-75 | typed at `downlink-wait-proof-pushback`, drop a file |
