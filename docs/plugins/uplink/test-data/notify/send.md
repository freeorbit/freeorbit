# Notify contacts: edit and send

GM-20 is high risk (irreversible). Its edge cases are in [send-faults.md](send-faults.md).

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| The template holds `mara.lindqvist@gmail.test` and `mara.lindqvist@newmail.example.net`, and the subject and body can be edited | GM-20 | R-19 |
| Before Confirm, the send stand-in logs no connection | GM-20 | R-140 |
| In `gmail-notify-picked`, the confirmation shows 5 recipients | GM-20 | |
| C2 is told at its `TYPE=pref` email, C3 at its `PREF=1` email, and C4 at its first | GM-20 | R-50, R-138 |
| Each message is From the new address, with the subject and body as edited, after decoding | GM-20 | R-143 |
| No delivered message shows another recipient's address or name | GM-20 | R-139 |
| `gmail-notify-some-failed` names C2 and C4 as failed; Retry sends to those two only, and C1, C3, and C7 are never sent again | GM-20 | R-141, R-142 |
| After Retry, C4 is sent and C2 has failed again with its reason | GM-20 | R-141 |
| `gmail-notify-twelve-two-failed` shows 10 sent and C2 and C4 failed, with Retry on. The sign-in is still stored. Nothing is sent before Retry, and the 10 are never sent again | GM-20 | R-141, R-142 |
| `gmail-notify-by-hand` gives the five addresses and the message to copy, records C1 and C2 as told, and logs no SMTP | GM-20 | R-130 |
| Sent and told records are the same after a restart | GM-20 | R-142 |
| The template works with no model and AI never turned on | GM-20 | R-27 |
