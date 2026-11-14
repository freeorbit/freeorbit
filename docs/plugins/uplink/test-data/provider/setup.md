# Set up the new account

GM-06, high risk (outside input), input classes and edge cases in [setup-faults.md](setup-faults.md); GM-24 is in [assess/domain.md](../assess/imap.md). DS-GM-31, from `gmail-provider-writable-picked` unless a row says otherwise.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-174 | The guide names Fastmail here, and Proton in `gmail-provider-file-picked` | GM-06 | R-GM-109 | |
| C-GM-175 | The guide says the plugin cannot create the account, pay, or pass identity checks | GM-06 | | |
| C-GM-176 | The guide's signup link goes to the link stand-in | GM-06 | R-GM-114 | |
| C-GM-177 | Each refused `new-address` class leaves Move unable to start; a Well-formed one, off the provider's domain too, lets it start | GM-06, GM-24 | R-GM-19 | |
| C-GM-178 | No stand-in logs a request while the address is typed and checked | GM-06 | R-GM-115 | |
| C-GM-179 | `gmail-setup-signup-paused` resumes on Set up with Fastmail's guide | GM-06 | | |
| C-GM-180 | A pick changed before the address is entered changes the guide to the new provider | GM-04, GM-06 | | |
| C-GM-181 | The accepted address survives a restart, and Move shows it | GM-06 | | |
| C-GM-182 | The help says what I do on the provider's site, what the plugin cannot do, and when to come back | GM-06 | | walk |
| C-GM-183 | An accepted address is stored without its edge blanks (`new-address` Blanks at the edges), and Move and later phases show it so | GM-06 | R-GM-115, R-GM-158 | |
