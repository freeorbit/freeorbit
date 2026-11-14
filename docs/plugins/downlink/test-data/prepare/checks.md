# Downlink test data: checks


## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-DR-147 | Each `country` class in [../formats.md](../formats.md) gets its outcome, for every code in it, as the shipped rows give | DR-02 | R-DR-23, R-DR-25, R-DR-27, R-DR-49 | |
| C-DR-148 | At `downlink-lives-ch` a request can be kept by hand, with no due date worked out | DR-02 | R-DR-55 | |
| C-DR-149 | At `downlink-de-by-sent`, a change to `DE-BE` leaves the Bücherwurm request's law and due date unchanged. A complaint goes to the `DE-BE` regulator row | DR-02, DR-13 | R-DR-64 | |
| C-DR-150 | The help says the law depends on where I live, and that whether it reaches a company outside Europe is for the company to answer | DR-02 | | walk |
| C-DR-135 | `bucher`, `BUCHER`, and `Bücher` typed in NFD each find both Bücherwurm (stored NFC) and Bücherstube (stored NFD) | DR-03 | R-DR-53 | |
| C-DR-136 | Each result shows only the contact shapes its entry has, and its check date: email, form, post, or all three | DR-03 | R-DR-59 | |
| C-DR-137 | Entries for where I live come first, and all 30 stay listed:<br>• at `downlink-lives-gb`, everywhere and GB before NO and DE<br>• at `downlink-lives-de-by`, DE entries move up<br>• inside each group, by name: Bücherstube (NFD) before Bücherwurm (NFC) | DR-03 | R-DR-59 | |
| C-DR-138 | With the search empty at `downlink-four-not-sent`, the four companies on my list are listed | DR-03 | | |
| C-DR-139 | Picking three new companies adds each as Not sent, counted in Ask | DR-03 | | |
| C-DR-140 | Picking Bright Kettle at `downlink-four-not-sent` opens it, with a line saying it is already there | DR-03 | | |
| C-DR-141 | Picking Bright Kettle, Quillon Bank, and Fjordlys adds the two new ones and opens Quillon Bank | DR-03 | | |
| C-DR-142 | Tamarind Outfitters says the law may not reach it, and can still be added | DR-03 | | |
| C-DR-143 | At `downlink-list-v2-arrived`, the sent Bright Kettle request keeps `privacy@brightkettle.test`. Ostrava Lamps stays on my list with `privacy@ostravalamps.test`, still Not sent | DR-03 | R-DR-33, R-DR-34 | |
| C-DR-144 | With medium's 300 entries, search still finds every named entry | DR-03 | R-DR-24 | |
| C-DR-145 | The help says where the list comes from, that it may be out of date, and that the company's own privacy policy has the last word | DR-03 | | walk |
| C-DR-146 | The shipped list holds no `.test`, `.invalid`, `example.`, `TEST-`, or canary value | DR-03 | R-DR-32 | |
| C-DR-128 | Moss & Pike, entered with an email, a form, or a postal address, is added as Not sent, and the row says I added it | DR-04 | R-DR-17 | |
| C-DR-129 | A name with no contact adds nothing. In every field, `typed-text` Empty or blanks only counts as empty, and Zero-width marks count as content | DR-04 | R-DR-63 | |
| C-DR-130 | Names and addresses in `typed-text` Markup and hidden marks, Mixed scripts, and Long are shown as plain text, as typed | DR-04 | R-DR-50, R-DR-58 | |
| C-DR-131 | Each `email-address` and `form-url` class gets its outcome under the field, and Save waits on a refused one | DR-04 | R-DR-42, R-DR-43 | |
| C-DR-132 | A form address that is not `https` (`form-url` Not an `https` URL) is refused under the field; Save waits | DR-04 | R-DR-43 | |
| C-DR-133 | A typed company's domain is the registered domain of its contact:<br>• `privacy@mail.mosspike.test` gives `mosspike.test`<br>• form-only `https://forms.mosspike.co.uk/r` gives `mosspike.co.uk`<br>• post-only gives none<br>• email and form on different domains give both | DR-04, DR-05 | R-DR-45, R-DR-51 | |
| C-DR-134 | The help says where a privacy contact is usually found: the privacy policy, near "data protection" or "your rights" | DR-04 | | walk |
| C-DR-125 | Each `company-name` matching class in [by-hand.md](checks.md) gets its outcome: the same name opens that company, a list entry's name uses that entry and says so, any other name is new | DR-04 | R-DR-53, R-DR-54 | |
| C-DR-126 | I can edit Moss & Pike's contact | DR-04 | | |
| C-DR-127 | Remove asks first, and says its requests go with it | DR-04, DR-17 | | |

## Input classes

Each is typed at `downlink-four-not-sent`, where Moss & Pike is on my list, then saved.

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `company-name` | At and past the limit | 200 code points; 201; 10,000, mixing right-to-left text, emoji, and combining marks | 200 is kept; longer stops at 200, with a message; counted in code points | DR-04 | R-DR-50 |
| `company-name` | Same as one on my list | `MOSS & PIKE`; two spaces + `Moss & Pike` + a tab; U+00A0 + `Moss & Pike` + U+3000; `Kühn Ệlan Ñ` in NFD, after adding it in NFC | Opens that company; adds no second row | DR-04 | R-DR-53, R-DR-54, R-DR-63 |
| `company-name` | Matches a list entry not on my list | `quillon bank` with `privacy@quillon-own.test`; `Bücherwurm` in NFD against the NFC entry | Uses the list entry and says so, with the contact I typed | DR-04 | R-DR-17, R-DR-53, R-DR-54 |
| `company-name` | Not the same name | `Moss  & Pike`, with a double space inside; `Moss & Pike` + U+FEFF | Added as a new company | DR-04 | R-DR-54, R-DR-63 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pr-15 | Move: GB to `DE-BY`, to NO, to CH, and to `DE-BY` then back to GB. Start: `downlink-where-mixed-letters`, and `downlink-medium-mix` with its unsent letters part edited. Pairwise | After each move:<br>• each sent request keeps its law, regulator, and due date, and says so<br>• Bright Kettle stays UK GDPR, the ICO, 2026-05-20<br>• each letter as sent is the same, byte for byte<br>• at medium, every sent request matches its manifest row from before<br>• unedited unsent letters are redrafted under the new law<br>• in CH they become kept by hand, with no due date<br>• edited ones keep my text and canary, with a note to check it<br>• back in GB, "Use the template" gives the GB template | DR-02, DR-07 | R-DR-24, R-DR-34, R-DR-64, R-DR-88 | stored in `downlink-where-mixed-letters` or `downlink-medium-mix`, change where I live |
| pr-17 | DE picked with no state, then quit; and Save pressed twice | Where I live stays GB, never DE without a state. One change, none applied twice | DR-02 | R-DR-86 | typed at `downlink-where-mixed-letters`, Save |
| pr-18 | After a move to `DE-BY`, Bright Kettle's sent date corrected to 2026-04-18, at 23:30 and at 00:30 local | It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged | DR-02, DR-08 | R-DR-60, R-DR-64 | date at `downlink-where-mixed-letters`, correct sent date |
| pr-12 | Save pressed twice quickly, and the app quit between Save and the row showing | One row at most. After a restart there is a whole row or none | DR-04 | R-DR-22 | typed at `downlink-four-not-sent`, Save |
| pr-13 | Email changed after send, with a canary in the old and the new value | The sent request keeps the old address. Its letter as sent still holds the old value and `DLCANARY-D21-1`, byte for byte | DR-04 | R-DR-34 | stored in `downlink-hand-sent`, Edit |
| pr-14 | Removing Moss & Pike, with a canary in every field and in its request | It asks first, naming the request. Afterwards no canary from it is on disk | DR-04, DR-17 | R-DR-08, R-DR-35 | stored in `downlink-hand-sent`, Remove |
