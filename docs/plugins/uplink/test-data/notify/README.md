# Uplink test data: notify contacts

Flows: Notify contacts
Covers: GM-19, GM-20

Choosing who to tell, editing the template, and sending from the new address, or copying the message out where the app cannot send, all with AI off and no model. D36 is also the base of D24's GM-30 states, through `gmail-notify-ready`.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Rules R-138 to R-144 |
| [data.md](data.md) | D36, the contacts to tell |
| [states.md](states.md) | The `gmail-notify-` states |
| [pick.md](pick.md) | Choose who to tell (GM-19) |
| [send.md](send.md) | Edit and send (GM-20) |
| [send-faults.md](send-faults.md) | Send edge cases (GM-20) |
| [gaps.md](gaps.md) | Open questions |
