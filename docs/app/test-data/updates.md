# App test data: updates

Flows: Update the app
Covers: APP-05, APP-20. Both are high risk. They rely on the `update-feed` and `install-lines` classes in [formats.md](formats.md#input-classes).

## Rules

| ID | Category | Rule | Stories | Accepted |
| --- | --- | --- | --- | --- |
| R-APP-51 | Stand-ins | `updates.test` serves each feed variant, signed with `APPKEY-update-0001`, or `-0002` for the wrong key; only a debug build points its update address there | APP-20 | 2026-11-14 |

## Datasets

### DS-APP-8. Feeds

Covers: APP-05, APP-20
Starts from: `app-small`, `app-update-ready`, `app-paused-waiting`

| | |
| --- | --- |
| Seed and size | `1114`, small |
| Stand-ins | `updates.test` (R-APP-51); the next build (R-APP-53) |

## Journey states

| State | What is already done |
| --- | --- |
| `app-update-ready` | `app-small`; the feed offers the next build (R-APP-53) |

## Checks

| ID | Check | Stories | Rules | By |
| --- | --- | --- | --- | --- |
| C-APP-87 | A check reaches only `updates.test`, and only on Check now or when allowed at launch | APP-20 | R-APP-05 | |
| C-APP-88 | Install says which journeys pause; after the restart each is at the same item | APP-20 | R-APP-17 | |
| C-APP-89 | A built-in plugin updates with the app and keeps its progress and data | APP-05 | R-APP-40 | |
| C-APP-90 | Downlink's new host line keeps it off with its data, the line is shown; accept turns it on and offers resume; refuse keeps it off | APP-05 | R-APP-53 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| up-01 | Kill during install: after download, during unpack | Next launch runs one whole version; journeys at the same item | APP-20 | R-APP-42 | stored in `app-update-ready`, install |
| up-02 | Downlink, with the new line, was the last used | Launch offers to approve, then resumes | APP-05, APP-11 | | stored in `app-update-ready`, restart |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-32 | gap | Trust | Is a feed with the same version, an older one, or a pre-release ignored, or reported? | APP-20, APP-36 |
