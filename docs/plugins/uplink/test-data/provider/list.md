# Choose a provider: the list and the pick

GM-03 and GM-04, low risk. DS-GM-30, from `gmail-provider-list-open` unless a row says otherwise.

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-GM-157 | Every provider in the shipped list shows, one row each | GM-03 | R-GM-110 | |
| C-GM-158 | Each row states privacy, price, own domain, encryption, and storage | GM-03 | | |
| C-GM-159 | Each price names the free tier, or that there is none, and when a domain or encryption needs a paid plan; there is no full price table | GM-03 | R-GM-111 | |
| C-GM-160 | The snapshot's date shows, with advice to check prices on the provider's site | GM-03 | R-GM-112 | |
| C-GM-161 | A provider's site link goes to the link stand-in, which logs it | GM-03 | R-GM-114 | |
| C-GM-162 | No score, rank, match, or "recommended" shows, and no row is hidden | GM-03 | | |
| C-GM-163 | The order is the list's, for Mara, for Tomás at `gmail-imap-at-setup`, and after a restart | GM-03 | R-GM-113 | |
| C-GM-164 | Unit: from v1 to v2, P5 is one more row with the same five facts | GM-03 | R-GM-110 | |
| C-GM-165 | Build: each of the five one-gap lists fails, naming the provider and the blank fact; no list with a gap reaches a screen | GM-03 | R-GM-234 | |
| C-GM-166 | The help says what each column means, and that nothing is scored or picked for me | GM-03 | | walk |
| C-GM-167 | Nothing is picked when the list opens | GM-04 | | |
| C-GM-168 | Picking Fastmail gives `gmail-provider-writable-picked`, and the pick survives a restart | GM-04 | R-GM-109 | |
| C-GM-169 | Unit: P3 picked on v1, then v2 arrives; P3 stays picked | GM-04 | R-GM-110 | |
| C-GM-170 | Unit: P4 picked on v1, then v3 arrives without P4; the pick reads as none | GM-04 | R-GM-233 | |
| C-GM-171 | In `gmail-provider-pick-dropped`, the pick reads as none and Set up asks me to pick again | GM-04 | R-GM-233 | |
| C-GM-172 | In `gmail-provider-repicked`, the Fastmail stand-in still holds every copied message, and its log shows no delete or EXPUNGE, and Move notes "Copied to Fastmail" | GM-04 | R-GM-116, R-GM-121 | |
| C-GM-173 | The same help says I can change the pick later and copied mail stays | GM-04 | | |
