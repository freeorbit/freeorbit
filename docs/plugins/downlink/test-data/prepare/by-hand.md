# Downlink test data: adding a company by hand

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-128 | Moss & Pike, entered with an email, a form, or a postal address, is added as Not sent, and the row says I added it | DR-04 | R-DR-17 | |
| C-DR-129 | A name with no contact adds nothing. In every field, `typed-text` Empty or blanks only counts as empty, and Zero-width marks count as content | DR-04 | R-DR-63 | |
| C-DR-130 | Names and addresses in `typed-text` Markup and hidden marks, Mixed scripts, and Long are shown as plain text, as typed | DR-04 | R-DR-50, R-DR-58 | |
| C-DR-131 | Each `email-address` and `form-url` class gets its outcome under the field, and Save waits on a refused one | DR-04 | R-DR-42, R-DR-43 | |
| C-DR-132 | A form address that is not `https` (`form-url` Not an `https` URL) is refused under the field; Save waits | DR-04 | R-DR-43 | |
| C-DR-133 | A typed company's domain is the registered domain of its contact:<br>• `privacy@mail.mosspike.test` gives `mosspike.test`<br>• form-only `https://forms.mosspike.co.uk/r` gives `mosspike.co.uk`<br>• post-only gives none<br>• email and form on different domains give both | DR-04, DR-05 | R-DR-45, R-DR-51 | |
| C-DR-134 | The help says where a privacy contact is usually found: the privacy policy, near "data protection" or "your rights" | DR-04 | | walk |

## Input classes

Each is typed at `downlink-four-not-sent`, where Moss & Pike is on my list, then saved.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `company-name` | At and past the limit | 200 code points; 201; 10,000, mixing right-to-left text, emoji, and combining marks | 200 is kept; longer stops at 200, with a message; counted in code points | DR-04 | R-DR-50 |
| `company-name` | Same as one on my list | `MOSS & PIKE`; two spaces + `Moss & Pike` + a tab; U+00A0 + `Moss & Pike` + U+3000; `Kühn Ệlan Ñ` in NFD, after adding it in NFC | Opens that company; adds no second row | DR-04 | R-DR-53, R-DR-54, R-DR-63 |
| `company-name` | Matches a list entry not on my list | `quillon bank` with `privacy@quillon-own.test`; `Bücherwurm` in NFD against the NFC entry | Uses the list entry and says so, with the contact I typed | DR-04 | R-DR-17, R-DR-53, R-DR-54 |
| `company-name` | Not the same name | `Moss  & Pike`, with a double space inside; `Moss & Pike` + U+FEFF | Added as a new company | DR-04 | R-DR-54, R-DR-63 |
