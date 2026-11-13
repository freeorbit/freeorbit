# Optional assistant: the proposal

GM-29 is high risk (outside input). Starts from `gmail-ask-guides` unless a row says otherwise.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Each link shows its whole address and does not open from the panel; the link stub logs no open | GM-29 | R-32 |
| A link off S1's mail sites is marked; another address on `netflix.com` is not | GM-29 | R-56 |
| Save leaves out non-https links, and the panel says so before Save | GM-29 | R-77 |
| `asst-steps-broken` offers no Save, and the panel says it could not use the answer | GM-29 | R-77 |
| Sources show whole and do not open; only https pages the read stub served are listed | GM-29 | R-79 |
| Saving on S4 stores mine with its sources; the shipped guide is unchanged | GM-29, GM-31 | |
| Saving on S2, where mine exists, asks, then replaces; "Use our guide" returns to the shipped one | GM-29, GM-31 | |
| No proposal or Save changes a status | GM-29 | |
| Turning AI off keeps the shipped guide, mine, and the status | GM-29 | |
| In `gmail-ask-guides-mine-over-ours`, Save on S5 asks first: mine is replaced, our guide stays, and Use our guide brings it back, as frame `gm-confirm-replace-guide` shows | GM-29, GM-31 | |
| Cancel at that ask leaves mine, ours, the tab, and the status as they were | GM-29, GM-31 | |
| Confirming replaces mine with the proposal and its two sources, with no note; Use our guide then shows the shipped Etsy sections and removes mine | GM-29, GM-31 | R-89, R-90 |
| With AI off, the same state's S5 shows mine with Use our guide, no note, and no Check | GM-29, GM-31 | R-27 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `asst-userinfo-link` | `https://harbour-clinic.test@evil.invalid/x` | Marked; host shown as `evil.invalid` | GM-29 | R-56, R-77 | stored in `gmail-ask-guides`, Find on S4 |
| `asst-lookalike-link` | `harbour-cIinic.test` and its Punycode form | Both marked | GM-29 | R-56, R-76 | stored in `gmail-ask-guides`, Find on S4 |
| `asst-subdomain-port` | `help.harbour-clinic.test` and `:8443` on the service's host | Neither marked | GM-29 | R-56 | stored in `gmail-ask-guides`, Find on S4 |
| `asst-mixed-schemes` | `http:`, `mailto:`, `javascript:` links | Listed; left out on Save, and the panel says so | GM-29 | R-77 | stored in `gmail-ask-guides`, Find on S4 |
| `asst-unread-source` | Reply cites a page never read | Not listed as a source | GM-29 | R-79 | stored in `gmail-ask-guides`, Check on S1 |
| `asst-huge-reply` | A reply of 256 KB plus one byte, with 500 steps | Refused with a message; no proposal and no Save; mine, ours, and the status unchanged | GM-29 | R-92 | stored in `gmail-ask-guides`, Find on S4 |
| `asst-reply-at-limit` | A reply of exactly 256 KB | Shown as a proposal; Save keeps every step | GM-29, GM-31 | R-92 | stored in `gmail-ask-guides`, Find on S4 |
| `asst-save-restart` | App closed during Save | After a restart, mine is either all saved or unchanged | GM-29 | R-72 | stored in `gmail-ask-guides`, Save on S2 |
| `asst-replace-ours-restart` | App closed at the replace ask on S5 | After a restart: mine as before, ours unchanged, no note, no status change | GM-29, GM-31 | R-72 | typed at `gmail-ask-guides-mine-over-ours`, Save on S5 |
