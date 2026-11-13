# Set up the new account

GM-06, high risk (outside input), input classes and edge cases in [setup-faults.md](setup-faults.md); GM-24 is in [assess/domain.md](../assess/domain.md). D31, from `gmail-provider-writable-picked` unless a row says otherwise.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| The guide names Fastmail here, and Proton in `gmail-provider-file-picked` | GM-06 | R-109 |
| The guide says the plugin cannot create the account, pay, or pass identity checks | GM-06 | |
| The guide's signup link goes to the link stand-in | GM-06 | R-114 |
| Each refused `new-address` class leaves Move unable to start; a Well-formed one, off the provider's domain too, lets it start | GM-06, GM-24 | R-19 |
| No stand-in logs a request while the address is typed and checked | GM-06 | R-115 |
| `gmail-setup-signup-paused` resumes on Set up with Fastmail's guide | GM-06 | |
| A pick changed before the address is entered changes the guide to the new provider | GM-04, GM-06 | |
| The accepted address survives a restart, and Move shows it | GM-06 | |
| The help says what I do on the provider's site, what the plugin cannot do, and when to come back | GM-06 | |
| All of the above with AI off and no model | GM-06 | R-27 |
| An accepted address is stored without its edge blanks (`new-address` Blanks at the edges), and Move and later phases show it so | GM-06 | R-115, R-158 |
