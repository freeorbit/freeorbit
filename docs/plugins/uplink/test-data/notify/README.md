# Uplink test data: notify contacts

Flows: Notify contacts
Covers: GM-19, GM-20

Choosing who to tell, editing the template, and sending from the new address, or copying the message out where the app cannot send, all with AI off and no model. DS-GM-36 is also the base of DS-GM-24's GM-30 states, through `gmail-notify-ready`.

| File | Holds |
| --- | --- |
| [rules.md](rules.md) | Rules R-GM-138 to R-GM-144, R-GM-215, R-GM-216 |
| [data.md](data.md) | DS-GM-36, the contacts to tell |
| [states.md](states.md) | The `gmail-notify-` states |
| [pick.md](pick.md) | Choose who to tell (GM-19) |
| [send.md](send.md) | Edit and send (GM-20): checks, input classes, edge cases |
| [gaps.md](gaps.md) | Open questions |
