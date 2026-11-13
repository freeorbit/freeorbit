# Assess: own domain

GM-24, low risk. It joins Set up, whose data is in [provider/](../provider/README.md). Tomás, from `gmail-imap-at-setup`.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `tomas@okafor.example.org` and `mail@okafor.example.org` are accepted at Set up | GM-24 | R-19 |
| The own-domain note shows with the Advanced tag, and says the registrar and the provider handle the domain and DNS | GM-24 | |
| No stand-in logs a request while the address is entered | GM-24 | R-31, R-32 |
| Forwarding and the notify template use `tomas@okafor.example.org` | GM-24 | |
| All of the above with AI off and no model | GM-24 | R-27 |
