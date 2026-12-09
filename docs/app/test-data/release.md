# App test data: release

Flows: Release a version
Covers: APP-27, APP-34, APP-35, APP-36. APP-35 is high risk; APP-38 waits for chunk 19j. APP-34's macOS app is shown by DS-APP-12's runs.
Shared rules used: R-APP-02, R-APP-10, R-APP-21, R-APP-22.

## Rules

| ID | Category | Type | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- | --- |
| R-APP-52 | Stand-ins | craft | Release checks run on a stand-in CI and a stand-in release store; `APPKEY-sign-0001`, holding `APPCANARY-signkey-0001`, is read only after a stand-in approval | APP-27, APP-34, APP-35, APP-36 | 2026-11-14 |

## Datasets

### DS-APP-12. Release runs

Covers: APP-27, APP-34, APP-35, APP-36
Starts from: none, CI runs only

| | |
| --- | --- |
| Seed | `1114` |
| Tags | `v0.9.0` on main; `v0.9.0` on a side branch; `v0.9.1-rc.1` on main; a version copy at `0.8.9` |
| Changelog | Notes for each version, naming Linux and Windows versions |
| macOS | Each tag builds the Apple Silicon app and opens it once on a fresh home.<br>Outcomes for `v0.9.0` and `v0.9.1-rc.1`:<br>• it builds and launches<br>• it fails to build<br>• it builds and fails its launch |
| Checked in | What every run keeps out, the macOS job included:<br>• the side-branch tag starts no job<br>• the `0.8.9` copy makes no installer and no macOS app<br>• no draft or pre-release holds a macOS file<br>• no feed has a `darwin` entry<br>• `APPCANARY-signkey-0001` is in no job's log |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| rl-01 | Which job fails: Linux or Windows, after one installer is signed; or the macOS build, or its launch | Linux or Windows: no draft. macOS: the draft holds both installers and no macOS file. Either way, no feed names a file that is not there or a macOS file | APP-34, APP-35 | R-APP-52 | stored in a CI run of `v0.9.0`, sign |
| rl-02 | Approval refused, then the same tag run again and approved | One draft | APP-35 | R-APP-52 | stored in a CI run of `v0.9.0`, approve |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-38 | gap | Shipping | Is a stand-in CI enough to show the key stays out of the build logs, or does it take a real CI run? | APP-35 |
