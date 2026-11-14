# Set up the new account

GM-06, high risk (outside input), input classes and edge cases in [setup-faults.md](setup-faults.md); GM-24 is in [assess/domain.md](../assess/domain.md). D31, from `gmail-provider-writable-picked` unless a row says otherwise.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-174 | The guide names Fastmail here, and Proton in `gmail-provider-file-picked` | GM-06 | R-109 | |
| C-175 | The guide says the plugin cannot create the account, pay, or pass identity checks | GM-06 | | |
| C-176 | The guide's signup link goes to the link stand-in | GM-06 | R-114 | |
| C-177 | Each refused `new-address` class leaves Move unable to start; a Well-formed one, off the provider's domain too, lets it start | GM-06, GM-24 | R-19 | |
| C-178 | No stand-in logs a request while the address is typed and checked | GM-06 | R-115 | |
| C-179 | `gmail-setup-signup-paused` resumes on Set up with Fastmail's guide | GM-06 | | |
| C-180 | A pick changed before the address is entered changes the guide to the new provider | GM-04, GM-06 | | |
| C-181 | The accepted address survives a restart, and Move shows it | GM-06 | | |
| C-182 | The help says what I do on the provider's site, what the plugin cannot do, and when to come back | GM-06 | | walk |
| C-183 | An accepted address is stored without its edge blanks (`new-address` Blanks at the edges), and Move and later phases show it so | GM-06 | R-115, R-158 | |
