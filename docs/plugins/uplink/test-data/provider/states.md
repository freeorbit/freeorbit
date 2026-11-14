# Choose a provider and Set up: states

Each starts from an empty app home with DS-GM-27 `small`, Mara, AI off, no model, and a fixed today of 2026-11-13, unless the row says otherwise. The shipped list must have Fastmail and Proton (R-GM-109).

| State | What is already done |
| --- | --- |
| `gmail-provider-list-open` | From `gmail-assess-summary`, continued; the list is shown and nothing is picked |
| `gmail-provider-writable-picked` | From list-open: Fastmail picked; Set up shown, no address |
| `gmail-provider-pick-dropped` | From writable-picked, stored as data: the pick names Lanternmail, `lanternmail.test`, which the shipped list lacks (R-GM-233) |
| `gmail-provider-file-picked` | From list-open: Proton picked; Set up shown, no address |
| `gmail-provider-repicked` | From `gmail-move-mail-copied`: Proton picked in place of Fastmail |
| `gmail-setup-signup-paused` | From writable-picked: the guide shown, then paused and the app restarted |
| `gmail-setup-address-set` | From writable-picked: `mara.lindqvist@newmail.example.net` accepted; Move not started |
| `gmail-setup-file-address-set` | From file-picked: the same address accepted; Move not started |
| `gmail-setup-own-domain-set` | Tomás, from `gmail-imap-at-setup` with Fastmail: `tomas@okafor.example.org` accepted |
| `gmail-setup-ines-set` | Ines, from `gmail-assess-ines`: Fastmail picked, `ines.varga@newmail.example.net` accepted |
