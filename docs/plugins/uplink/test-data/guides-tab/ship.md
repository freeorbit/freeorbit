# Guides tab: shipped catalog

GM-41 is high risk (outside input, privacy). Starts from `gmail-gtab-dev-build` and D26.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| The everyday build shows no Add to shipped catalog, in Review or on a found guide | GM-41 | R-86 |
| In the developer build, Add on S1 writes S1's TOML in the scratch copy: name, public domains, category, tasks, sources, date checked | GM-41 | R-41, R-65 |
| The file holds no counts, kinds, mail dates, addresses, unsubscribe link, flags, or canary | GM-41 | R-42, R-87 |
| Delete account is left out, and the preview says that guide stays on this computer | GM-41 | |
| The preview shows the new file beside the one it replaces; git shows a changed file and no new commit | GM-41 | R-41 |
| S1's found guide matches ours after trimming, so only its date and sources change | GM-41 | |
| S9, moved to Work by the user, is written as Social | GM-41 | |
| S5's found guide for the added task is left out, with the same preview note | GM-41 | |
| Only `tools/testdata` archives are used | GM-41 | R-20 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `ship-trim-only` | Sections differ only by edge spaces | A match: date and sources only | GM-41 | | stored in `gmail-gtab-dev-build`, Add on S1 |
| `ship-case-only` | Sections differ only by case | Not a match: the steps change | GM-41 | | stored in `gmail-gtab-dev-build`, Add on S1 |
| `ship-new-service` | A real-domain service the catalog lacks | My category, and only the guide's link and source domains | GM-41 | R-87 | stored in `gmail-gtab-dev-build`, Add |
| `ship-toml-escapes` | Text with `"""`, backslashes, CRLF, control characters, every script | Reads back unchanged | GM-41 | R-65 | stored in `gmail-gtab-dev-build`, Add on S1 |
| `ship-canary-sweep` | Every R-21 canary planted for the service, and a flag reason | None in the file | GM-41 | R-21, R-42 | stored in `gmail-gtab-dev-build`, Add on S9 |
| `ship-file-changed` | The target file was edited in the scratch copy since the build | The preview shows that edited file as the one replaced | GM-41 | R-41 | stored in `gmail-gtab-dev-build`, Add on S9 |
