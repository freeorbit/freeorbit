# App test data: release

Flows: Release a version
Covers: APP-27, APP-34, APP-35, APP-36. APP-35 is high risk; APP-38 waits for chunk 19j.
Shared rules used: R-APP-02, R-APP-10, R-APP-21, R-APP-22, R-APP-25, R-APP-26.

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-APP-52 | Stand-ins | Release checks run on a stand-in CI and a stand-in release store; `APPKEY-sign-0001`, holding `APPCANARY-signkey-0001`, is read only after a stand-in approval | APP-27, APP-34, APP-35, APP-36 | 2026-11-14 |

## Datasets

### DS-APP-12. Release runs

Covers: APP-27, APP-34, APP-35, APP-36
Starts from: none, CI runs only

| | |
| --- | --- |
| Seed | `1114` |
| Tags | `v0.9.0` on main; `v0.9.0` on a side branch; `v0.9.1-rc.1` on main; a version copy at `0.8.9` |
| Changelog | Notes for each version, naming Linux and Windows versions |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-APP-108 | A release tag on a commit off main starts no build | APP-34 | R-APP-26 | |
| C-APP-109 | A version copy that disagrees with another, or with the tag, stops the build | APP-34 | | |
| C-APP-110 | The build runs none of `pnpm check`'s steps | APP-34 | | |
| C-APP-111 | Signing waits on approval; refused, nothing is staged | APP-35 | R-APP-52 | |
| C-APP-112 | The draft holds both installers, their signatures, the feed file, and the notes naming the systems | APP-35 | R-APP-25 | |
| C-APP-113 | An rc tag is a pre-release, and its version never enters the feed | APP-36 | | |
| C-APP-114 | Publish checks for both installers, signatures, notes, and `latest.json` for a release; a draft missing one is not published | APP-27 | | |
| C-APP-115 | Until the address is set, the notes say this version does not update itself | APP-27 | | |
| C-APP-116 | An rc copy updates to the final version once it is published | APP-36 | | walk |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| rl-01 | The build fails after one installer is signed | No draft; no feed names a missing file | APP-35 | R-APP-52 | stored in a CI run of `v0.9.0`, sign |
| rl-02 | Approval refused, then the same tag run again and approved | One draft | APP-35 | R-APP-52 | stored in a CI run of `v0.9.0`, approve |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-38 | gap | Shipping | Is a stand-in CI enough to show the key stays out of the build logs, or does it take a real CI run? | APP-35 |
