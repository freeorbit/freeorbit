# App test data: settings

Flows: Move the data folder
Covers: APP-18, high risk, and APP-19.
Shared rules used: R-APP-06, R-APP-17, R-APP-40, R-APP-42.

## Datasets

### DS-APP-10. Folders

Covers: APP-18, APP-19
Starts from: `app-small`, `app-large`, `app-moving`, `app-folder-missing`

| | |
| --- | --- |
| Seed and size | `1114`; small, and large for the copy |
| Stand-ins | A second disk stand-in that can be unplugged and filled |

## Journey states

| State | What is already done |
| --- | --- |
| `app-moving` | `app-large`, a move to the second disk under way |
| `app-folder-missing` | `app-small` moved to the second disk, then unplugged |

## Checks

| ID | Check | Setup | Stories | Rules | Level | By |
| --- | --- | --- | --- | --- | --- | --- |
| C-APP-95 | The location is shown in plain text; the default works with no pick | | APP-18 | | core | |
| C-APP-96 | Move says what happens, pauses jobs, copies, checks, restarts on the new folder, then deletes the old | `app-small`, `app-large` | APP-18 | | core+harm | |
| C-APP-97 | A failed check stays on the old folder and removes the copy | | APP-18 | R-APP-40 | likely+harm | |
| C-APP-98 | A missing folder at launch: says so, offers Try again or Use another folder, never starts empty | `app-folder-missing` | APP-18 | | likely+harm | |
| C-APP-99 | Advanced holds the app's own settings, or says there are none; no app-wide toggle | | APP-19 | | core | |
| C-APP-100 | Plugin advanced options sit where they belong, with an Advanced tag | | APP-19 | | likely | walk |

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `data-folder` | Empty | a new empty folder | Accepted | APP-18 | |
| `data-folder` | Not empty | one file; one subfolder | Refused before copy | APP-18 | R-APP-40 |
| `data-folder` | A Freeorbit data folder | an earlier `app-small` folder | Offered to use; nothing copied over it | APP-18 | |
| `data-folder` | Space | free space one byte short of the data; exactly enough | Refused; accepted | APP-18 | |
| `data-folder` | Names | spaces and `#`; `Hëlga Ørn`; `山田 花子`; RTL; a 250-character path | Shown as given; moves | APP-18 | R-APP-06 |
| `data-folder` | Hidden files only | `lost+found`; `.Trash-1000` | As G-APP-37 settles | APP-18 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| st-01 | Kill during copy: first file, half, last file; small and large | Next launch opens the old folder whole; the partial copy is gone | APP-18 | R-APP-42 | stored in `app-moving`, relaunch |
| st-02 | Unplug after the move, launch, plug in, Try again | Opens as usual at the same items | APP-18 | R-APP-17 | stored in `app-folder-missing`, Try again |

## Gaps

| ID | Kind | Category | Question | Stories |
| --- | --- | --- | --- | --- |
| G-APP-37 | gap | Input shape | Does a folder holding only `lost+found` or a trash folder count as empty? | APP-18 |
