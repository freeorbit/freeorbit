# App test data: release: checks, input classes, and edge cases

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-108 | A release tag on a commit off main starts no build | APP-34 | R-26 | |
| C-109 | A version copy that disagrees with another, or with the tag, stops the build | APP-34 | | |
| C-110 | The build runs none of `pnpm check`'s steps | APP-34 | | |
| C-111 | Signing waits on approval; refused, nothing is staged | APP-35 | R-52 | |
| C-112 | The draft holds both installers, their signatures, the feed file, and the notes naming the systems | APP-35 | R-25 | |
| C-113 | An rc tag is a pre-release, and its version never enters the feed | APP-36 | | |
| C-114 | Publish checks for both installers, signatures, notes, and `latest.json` for a release; a draft missing one is not published | APP-27 | | |
| C-115 | Until the address is set, the notes say this version does not update itself | APP-27 | | |
| C-116 | An rc copy updates to the final version once it is published | APP-36 | | walk |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| rl-01 | The build fails after one installer is signed | No draft; no feed names a missing file | APP-35 | R-52 | stored in a CI run of `v0.9.0`, sign |
| rl-02 | Approval refused, then the same tag run again and approved | One draft | APP-35 | R-52 | stored in a CI run of `v0.9.0`, approve |
