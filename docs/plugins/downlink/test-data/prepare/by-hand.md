# Downlink test data: adding a company by hand

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Moss & Pike, entered with an email, a form, or a postal address, is added as Not sent, and the row says I added it | DR-04 | R-17 |
| A name with no contact adds nothing | DR-04 | R-63 |
| A bad email, or a form that is not an `https` address, says what is wrong under the field, and Save waits | DR-04 | R-42, R-43 |
| A typed company's domain is the registered domain of its contact:<br>• `privacy@mail.mosspike.test` gives `mosspike.test`<br>• form-only `https://forms.mosspike.co.uk/r` gives `mosspike.co.uk`<br>• post-only gives none<br>• email and form on different domains give both | DR-04, DR-05 | R-45, R-51 |
| The help says where a privacy contact is usually found: the privacy policy, near "data protection" or "your rights" | DR-04 | |
| With AI off and no model, the step finishes and the assistant stub records zero calls | DR-04 | R-29 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pr-01 | Name, email, form, and post each set to a single `White_Space` character, then to a mix of them | Nothing is added. A field that is only blank counts as empty | DR-04 | R-63 | typed at `downlink-four-not-sent`, Save |
| pr-02 | Name set to U+200B alone, U+180E alone, and `Moss & Pike` + U+FEFF | Each is content: it is not trimmed, it is not blank, and it does not match Moss & Pike | DR-04 | R-63 | typed at `downlink-four-not-sent`, Save |
| pr-03 | Emails `privacy@`, `@mosspike.test`, `a@@mosspike.test`, `a b@mosspike.test`, and `privacy@mosspike..test` | Each is refused under the field | DR-04 | R-42 | typed at `downlink-four-not-sent`, Save |
| pr-04 | Emails `a+tag@sub.mosspike.test`, `"a b"@mosspike.test`, `privacy@[192.0.2.1]`, `privacy@bücher.test`, and `josé@bücher.test` | All five are accepted | DR-04 | R-42 | typed at `downlink-four-not-sent`, Save |
| pr-05 | Forms `http://mosspike.test/f`, `mosspike.test/f`, `javascript:alert(1)`, `data:text/html,x`, and `https:// mosspike.test` | Each is refused, and Save waits | DR-04 | R-43 | typed at `downlink-four-not-sent`, Save |
| pr-06 | Forms `HTTPS://MossPike.TEST/f` and `https://bücher.test/privacy` | Both are accepted as `https` | DR-04 | R-43 | typed at `downlink-four-not-sent`, Save |
| pr-07 | A 10,000-character name, names of exactly 200 and 201 characters, and a 5,000-character postal address, mixing right-to-left text, emoji, and combining marks | The 10,000 and 201 names stop at 200, with a message. Characters are counted as code points. The 5,000-character address is kept whole, as plain text | DR-04 | R-50 | typed at `downlink-four-not-sent`, Save |
| pr-08 | Names `<b>Moss</b> & Pike`, U+202E + `ekiP & ssoM`, `[x](javascript:alert(1))`, and the `sh-names` variants | Each is shown as plain text, and nothing runs | DR-04 | R-58 | typed at `downlink-four-not-sent`, Save |
