# Crosslink test data: move

Flows: A browser's move
Covers: PW-05, PW-06, PW-07, PW-08

PW-09 and PW-10 join when their chunk starts. The export files' input classes are in [formats.md](formats.md#input-classes). PW-05 and PW-07 read only shipped guides, and start from `pw-prepared` and `pw-brought-in`.

## Datasets

### DS-PW-01. Two people's browser exports

Covers: PW-01, PW-02, PW-05, PW-06, PW-07, PW-08
Starts from: `pw-exported`, `pw-mac-exported`

| Part | Value |
| --- | --- |
| Seed and size | `0x5057`, `small` unless a test names another ([core.md](core.md#size-profiles)) |
| People | Tamsin's three Chromium exports on Windows; Oren's Firefox, Brave, Safari ZIP, and Apple Passwords exports on macOS |
| Where | Each export in its temp home's stand-in Downloads, beside R-PW-08's decoys; R-PW-07's browser stores in their places |
| Markers | `PWMARK-0001`–`0049` source names; `0050`–`0099` file and folder names; usernames `0100`–`0299` Tamsin's, `0300`–`0499` Oren's; hosts `pwmark-2000.test`–`pwmark-3999.test` Tamsin's, `pwmark-4000`–`5999` Oren's; `9500`–`9999` only in refused files |
| Canaries | Every password, note, `OTPAuth` secret, and address part past the host (R-PW-02) |
| Checked by | The R-PW-04 and R-PW-05 scans at each state's end, and each file's tally |

Each export holds:

- At least two usernames and three hosts no other source holds, so what a removal or a refusal takes away can be looked for.
- Shared passwords on 15% of entries, in groups of 2 to 6: one group inside a single file, one across Chrome and Edge, one across three of Oren's files, and one across Chrome and the work profile, whose file is never brought in with Chrome's.
- Sites in two sources: 40% of Edge's are in Chrome, 25% of Brave's in Firefox, 90% of Safari's in Apple Passwords.
- Hosts: a fifth from the shipped important list, the rest invented under `.test`.
- In each file, 4% with no username and two with no address. Chrome holds three Android app entries; Firefox two HTTP sign-ins; 10% of entries a note; 8% of Apple's an `OTPAuth` address. Half the addresses have a path or query, 1% user info.
- Firefox's times fall in the six years before the fixed today (R-APP-13).

The generator writes each file's tally beside the dataset: entries, sites, entries with no username, and its groups. A passing bring-in shows the tally's counts, and keeps the file's hosts and usernames and nothing else.

## Input classes

| Input | Class | Values | Expect | Stories | Rules |
| --- | --- | --- | --- | --- | --- |
| `typed-count` | Not a count | Empty; `-3`; `12.5`; `twelve` | Not taken; the source stays as it was | PW-08 | |
| `typed-count` | Zero | `0` as the manager's count | Taken, and differs from any count above zero | PW-08 | |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| `pw-bringin-batch` | One person's exports picked together, one refused ([formats.md](formats.md#input-classes)):<br>• past the size limit, a broken row, an unclosed quote, or not an export<br>• × that file first, middle, or last<br>• × a password it shares with a file that is read | The others are read, with groups found among them only.<br>• a password shared only with the refused file makes no group<br>• the step names the file left out; none of its markers is found<br>• each picked file keeps its bytes, size, modified time, and id<br>• no copy is found (R-APP-40) | PW-06 | R-PW-04, R-PW-05 | typed at `pw-exported` or `pw-mac-exported`, then bring in |
| `pw-bringin-interrupt` | A kill (R-APP-42), closing the step, or pausing the app × while the first file is read, between files, or while what was read is saved | After a restart or a return, no canary or hash is found.<br>• the picked files are unchanged<br>• no file is read again until I pick it again<br>• nothing of the interrupted batch is kept | PW-06 | R-PW-04, R-PW-05 | typed at `pw-exported`, then bring in Chrome, the work profile, and Edge together |
| `pw-bringin-apart` | Chrome brought in alone, then Edge alone, the same day or after a restart; they share passwords with each other and within each | Each file's own groups are found; no group joins Chrome and Edge, since nothing kept could match them; the R-PW-05 scan is clean | PW-06 | R-PW-05 | stored in `pw-exported`, then bring in Chrome, then Edge |
| `pw-check-differ` | The count that left, brought in or typed × the manager's count lower, higher, or 0 × a restart after marking checked | The usual reasons are listed; I can mark it checked; after a restart the difference still shows on the source | PW-08 | | typed at `pw-imported`, then mark checked |

## Journey states

| State | What is already done |
| --- | --- |
| `pw-exported` | From `pw-prepared` ([prepare.md](prepare.md)): Tamsin's Chrome, work profile, and Edge marked exported today; their files in the stand-in Downloads |
| `pw-mac-exported` | Oren on macOS, Prepare done; Firefox, Brave, Safari, and Apple Passwords marked exported today; their files in the stand-in Downloads |
| `pw-brought-in` | From `pw-exported`: Chrome and Edge brought in together, not imported; the work profile's file not brought in |
| `pw-imported` | From `pw-brought-in`: Chrome and Edge marked imported; the work profile imported without a bring-in; no count compared |

## Gaps

No open gaps: G-PW-01, G-PW-04, and G-PW-05 are answered in PW-06.8, PW-06.14, and PW-06.16 (D-PW-031, D-PW-034, D-PW-035).
