# Crosslink test data: codes

Flows: Two-factor codes
Covers: PW-11

PW-12, PW-13, and PW-17 join when their chunk starts.

## Datasets

PW-11 reads only the shipped authenticator and manager data, against the personas' picks in [core.md](core.md#personas). It uses no export and adds no dataset.

## Journey states

| State | What is already done |
| --- | --- |
| `pw-manager-set-up` | From `pw-manager-picked` ([prepare.md](prepare.md)): Bitwarden marked set up; where codes go not chosen |
| `pw-mac-manager-set-up` | Oren's sources ticked; KeePassXC picked and set up; where codes go not chosen |
