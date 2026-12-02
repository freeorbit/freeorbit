# App test data: settings

Flows: Move the data folder, Remove saved sign-ins
Covers: APP-18, high risk; APP-19; APP-45, on `gmail-fresh`; APP-48, whose tests make their own home folder and AppImage path; APP-49, high risk, its refusing keychain in a core test.
Shared rules used: R-APP-06, R-APP-17, R-APP-40, R-APP-42.

## Datasets

### DS-APP-10. Folders

Covers: APP-18, APP-19
Starts from: `app-small`, `app-large`, `app-moving`, `app-folder-missing`

| | |
| --- | --- |
| Seed and size | `1114`; small, and large for the copy |
| Stand-ins | A second disk: a folder, unplugged by renaming it away, filled by a debug-only free-space reading (D-APP-068) |

## Journey states

| State | What is already done |
| --- | --- |
| `app-large` | `app-medium` at large size, for the copy (D-APP-068) |
| `app-moving` | `app-large`, a move to the second disk under way |
| `app-folder-missing` | `app-small` moved to the second disk, then unplugged |
| `app-sign-ins` | `app-small` with Uplink's Gmail app password, its new mailbox's password, and the Claude key saved, test keys only (APP-49) |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `data-folder` | Empty | a new empty folder | Accepted | APP-18 | |
| `data-folder` | Not empty | one file; one subfolder | Refused before copy | APP-18 | R-APP-40 |
| `data-folder` | A Freeorbit data folder | an earlier `app-small` folder | Offered to use; nothing copied over it | APP-18 | |
| `data-folder` | Space | free space one byte short of the data; exactly enough | Refused; accepted | APP-18 | |
| `data-folder` | Names | spaces and `#`; `Hëlga Ørn`; `山田 花子`; RTL; a 250-character path | Shown as given; moves | APP-18 | R-APP-06 |
| `data-folder` | Hidden files only | `lost+found`; `.Trash-1000` | Accepted as empty; left alone (D-APP-067) | APP-18 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| st-01 | Kill during copy: first file, half, last file; small and large | Next launch opens the old folder whole; the partial copy is gone | APP-18 | R-APP-42 | stored in `app-moving`, relaunch |
| st-02 | Unplug after the move, launch, plug in, Try again | Opens as usual at the same items | APP-18 | R-APP-17 | stored in `app-folder-missing`, Try again |

## Gaps

None.
