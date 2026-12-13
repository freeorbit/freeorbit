# App test data: release

Flows: Release a version
Covers: APP-27, APP-34, APP-35, APP-36. APP-35 is high risk; APP-38 waits for chunk 19j. APP-34's macOS app is shown by DS-APP-12's runs, and APP-27's draft check by the `release-draft` classes.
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
| Changelog | Notes for each version, naming its Linux, Windows, and macOS versions, and saying this version does not update itself and the next is installed by hand |
| macOS | Each tag builds the Apple Silicon app and opens it once on a fresh home.<br>• a disk image, for people<br>• a packed app with its `.sig`, for the updater<br>Outcomes for `v0.9.0` and `v0.9.1-rc.1`:<br>• it builds and launches<br>• it fails to build<br>• it builds and fails its launch |
| Checked in | What every run keeps out, the macOS job included:<br>• the side-branch tag starts no job<br>• the `0.8.9` copy makes no installer and no macOS app<br>• no draft lacks the disk image, the packed app, or the packed app's signature<br>• each release's feed names the draft's packed app for `darwin-aarch64`<br>• a pre-release has no feed<br>• `APPCANARY-signkey-0001` is in no job's log |
| Published | Publish is run on the staged `v0.9.0` and `v0.9.1-rc.1` drafts in the stand-in release store. `latest.json` follows Tauri's updater static JSON: `version`, and `platforms.<os>-<arch>.url` and `.signature` |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `release-draft` | Complete | A release: AppImage, NSIS setup, disk image, packed app, a signature for each update file, notes, `latest.json`; a pre-release: the same with no `latest.json` | Published once: the release with `latest.json` attached, the pre-release marked as one | APP-27, APP-36 | R-APP-52 |
| `release-draft` | One part missing | Each in turn: the AppImage; the NSIS setup; the disk image; the packed app; one signature; the notes; `latest.json` on a release | Refused, naming what is missing; it stays a draft and nothing is public | APP-27 | R-APP-52 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| rl-01 | Which job fails: Linux or Windows, after one installer is signed; or the macOS build, or its launch | Any one failing: no draft and no feed.<br>• when macOS fails, Linux and Windows still build<br>• the same for `v0.9.1-rc.1` | APP-34, APP-35 | R-APP-52 | stored in a CI run of `v0.9.0`, sign |
| rl-02 | Approval refused, then the same tag run again and approved; or the macOS job fails, then only the failed jobs run again and pass | One draft, each file in it once, its feed naming only files in it | APP-34, APP-35 | R-APP-52 | stored in a CI run of `v0.9.0`, approve |
| rl-03 | The sign run of `v0.9.0` stopped part-way through its uploads, before or after the macOS files: cancelled, or still running; then publish is run | Publish refuses and nothing is public; a cancelled run leaves its part-filled draft for the maintainer | APP-27, APP-35 | R-APP-52 | stored in a CI run of `v0.9.0`, publish |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-38 | gap | Shipping | Is a stand-in CI enough to show the key stays out of the build logs, or does it take a real CI run? | APP-35 |
