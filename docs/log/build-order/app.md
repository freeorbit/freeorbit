# App build order

The App area's chunk notes: what a chunk row in the [build order](../build-order.md) holds, in full, while it is still to build. A done chunk keeps a one-line note. Find one with `npx wf doc:find '### <chunk>'`.

## Chunk notes

### CH-47

- Done 2026-11-28: the split licence's files with the plugin exception in force (D-APP-113), the community files, the fork-only DCO check, and FUNDING.yml with the three donation accounts.

### 19j

- Done 2026-11-28: freeorbit.org on GitHub Pages from freeorbit/freeorbit.github.io with HTTPS enforced, Publish pushing app/latest.json by a deploy key, the updater trying freeorbit.org then GitHub (D-APP-114), and mail forwarding through ImprovMX.

### CH-48

- Done 2026-11-28: `pnpm media:capture` shoots the real app on a hidden Xvfb display into `media/`, light and dark, with ffmpeg clips (D-APP-116, [media-capture.md](../../app/media-capture.md)).

### CH-54

- Done 2026-11-28: [launch-direction.md](../../app/launch-direction.md) holds the headline, the landing page, the hero loop, and the explainer (D-APP-117 to D-APP-121), with their shots in `media/shots.json`.

### CH-49

- Done 2026-11-28: the README on the launch direction, with `catalog` as its hero until CH-51's loop, and `media/social-preview.png` for Ken to upload under the repo's Settings.

### CH-57

- Done 2026-11-29: the Freeorbit look as the default, with Breeze kept and the Look choice in Settings ([freeorbit.md](../../design/looks/freeorbit.md)).

### CH-58

- Done 2026-11-29: calm motion and the Reduce motion switch ([states.md](../../design/states.md#motion)); the screen review deferred.

### CH-59

- Done 2026-11-29: Freeorbit's eight own glyphs ([icons.md](../../design/icons.md#the-freeorbit-looks-own-glyphs)), and the title bar drawn for both looks ([shell.md](../../design/pieces/shell.md#title-bar)); the screen review deferred to after CH-61.

### CH-61

- Done 2026-11-29: the app's own title bar in both looks and Use the system title bar ([shell.md](../../design/pieces/shell.md#title-bar)); tested by hand on KDE Wayland; code and screen review deferred to after CH-62.

### CH-68

- Done 2026-11-29: the docs as plain pages, Starlight later (D-APP-135); the tour; the roadmap from research, one source (D-APP-136); the press kit; light review, four fixes; screen run deferred (Ken), with the catalog's two new rows still to check.

### CH-67

- Done 2026-11-29: the Uplink, Downlink, and assistant pages, Make it yours, the nav, and seven shots (D-APP-134); light review with MOD-379 and ARCH-015 fixed; screen run deferred (Ken).

### CH-55

- Done 2026-11-29: the site's 13 drifts fixed against an audit of the stories and code, the site reading the app's own lists with `appFacts.test.ts`, the pre-release note, and robots, sitemap, and security.txt (D-APP-131 to D-APP-133); CH-67 and CH-68 take the rest. Code review deferred; deep screen run accepted, 22 held under Q-156.

### CH-66

- Done 2026-11-29: the copy moves its count every half second (D-GM-226), the running icon turns (D-DS-184), and media/ is shot again with motion and still stretches shortened (D-APP-130); deep review and deep screen run: 356 accepted, 22 held under Q-156, 3 unreachable under Q-155.

### CH-64

- Done 2026-11-29: the sidebar collapses to a 48px rail of icons by a button first in the status bar, Ctrl+B, or F9 (D-DS-181, APP-25.10); the deep screen run, with five frame drifts left to Q-156 (D-DS-183).

### CH-63

- Done 2026-11-29: Q-149's 104 held screens settled (D-DS-179), three app fixes (Tell's foot, PinnedFoot, dialogs over panes, D-DS-180); the screen run deferred.

### CH-62

- Done 2026-11-29: Settings in six sections (D-DS-177, APP-45), the deep review of CH-58 to CH-62 with its ten fixes, and the deep screen run; 104 screens held under Q-149 for a screen-fix chunk.

### CH-50

- Done 2026-11-28: freeorbit.org in Astro from `site/`, in the Freeorbit look ([website.md](../../app/website.md)), published by `site.yml` beside the update feed.

### CH-51

- Done 2026-11-29: the hero loop and explainer by `pnpm media:video`, with no voice or music, and the site's top bar.

### CH-69

- APP-46, written 2026-11-29 (D-APP-144): the setup's steps are Look, Comfort with the title bar, Updates, and the assistant; Skip setup on each; a fresh install only; a restore skips it.
- Step 2 done 2026-11-29: six `app-setup-` frames and Run setup again in `app-settings`, accepted (D-DS-185).
- Done 2026-11-30: built ahead of CH-52, with `app_state.setup_step` (D-APP-145) and the setup's scenarios; light review, three fixes.

### CH-52

- Done 2026-11-30: APP-47, the sidebar card and About's Support group (D-APP-146 to D-APP-149, D-DS-187), with the deep review and the deep screen run; 20 screens stay held under Q-156.

### CH-73

- Done 2026-12-02: the GNOME pass fixes, checked in a nested GNOME (X11) live VM with a CH-73 test build; a start in Home crashed the AppImage, so save dialogs start in Documents instead (D-APP-158).

### CH-72

- Done 2026-12-02: APP-49, Remove all in Settings, Data, with the `app-sign-ins` scenario; a manifest names its secrets (D-APP-159); the screen run deferred (Ken).

### CH-53

- The repo goes public after CH-47 to CH-52 and 19j.
- The launch posts.
- Once public, turn on private vulnerability reporting (Settings, then Security), which SECURITY.md points to. GitHub refuses it on a private repo.

### CH-83

- Done 2026-12-05: the Nebula look in the app and on freeorbit.org, D-DS-200 to D-DS-210, frames redrawn with no element moved (PR 390, main 5d19166f).

### CH-86

- Done 2026-12-06: Nebula's light, Daylight, in the app and on freeorbit.org (D-DS-211, D-DS-212), with no element moved in light.

### CH-84

- Done 2026-12-06: shots, clips, videos, and the social preview in Nebula and Daylight; PERF-105 measured, no dropped frames.

### CH-85

- Done 2026-12-06: Solid panels in Appearance (APP-26.15, D-DS-213 to D-DS-215, D-APP-167), migration 0011; no element moved, dark and light.

### CH-90

- Done 2026-12-06: the targeted screen run's trace (D-WF-107); its first real runs wait for CH-88's or CH-89's end (Q-169).

### CH-71

- A Flatpak manifest on Flathub, on the GNOME runtime for WebKitGTK, with its permissions kept to what the app uses: the data folder, the file picker, the network for a move, and the secret service (D-APP-169).
- Flathub updates it, so the app's own update check is off in that build. Flathub's review wants the public source and a release first.

### 39f

What launch does with a paused move, chosen in Settings (D-APP-092, APP-11.6 and APP-11.7).

### 39g1

Tables framed (D-DS-141).

### 39g2a

Grouped lists in one frame (D-DS-145, D-DS-146).

### 39g2b

Every other list in the Rows frame (D-DS-140, D-DS-142 to D-DS-144).

### 39h

Screen fixes (Q-145).

### 39i

Frames on ListDetail.

### 38z

State gaps, from [the gap register](../../design/gaps.md), and the first gates (D-DS-066).

### 38z2

The pieces the system lacks, split from 38z at its end on 2026-11-22.

### 39a

One set of styles for the frames and the ui-kit (D-DS-064), split in three at its Step 3 on 2026-11-22.

### 39c

Placeholder on every empty, loading, failed, and paused state (D-DS-067, gap 11).

### 39b

The gallery and the gates that need it (D-DS-065, D-DS-066).

### 39b1

The gallery, and what keeps it true.

### 39b2

Screens use the pieces, and one check holds it.

### 38i

Launch, plugins, and hand-over.

### 38i2

Models (APP-13, APP-14).

### 38i3

Folders, backup, and guide links (APP-18, APP-21, APP-24).

### 38m

The App's move to kit v0.69, in one chunk, since no code cites an App check.

### CH-88

- Done 2026-12-06: a scenario holds an update ready while a Guides run runs; app-confirm-update reached and its frame redrawn (D-APP-171, D-DS-218). gm-move and gm-move-check-imap stay under Q-155.

### CH-91

- Done 2026-12-07: Settings › Updates shows an update's notes as headings and lists, scrolling past 240px, with the ReleaseNotes piece (D-DS-219); APP-20.1 walked, installing 0.2.0 over 0.1.0 with data kept.

### CH-92

- Done 2026-12-09: the macOS job and llama.cpp pin built; run 48226795382 built all three platforms in 8 min and opened the Mac app on the privacy promise; APP-34.1 walked.
- Scope: a `macos` entry in Build's matrix on `macos-15`, `aarch64-apple-darwin` only, `--bundles dmg`, ad-hoc signing (`signingIdentity` `-`); its job may fail without failing Build, so Linux and Windows still release. The runner launches the built app, checks it stays up, and keeps a screenshot. llama.cpp b12017's macOS arm64 build pinned. Sign and stage and `feed.mjs` take no macOS file yet.

### CH-93

- Done 2026-12-09: run 48233043509 opened the Mac app on a fresh install, the resume offer, Uplink's Accounts, and the catalog; the deep screen run held 12 older screens under Q-170.
- Scope: a `title_bar_fixed` flag hides the Title bar row and setup's choice on macOS (D-DS-220); `minimumSystemVersion` 14.0; the macOS job also packs the updater's `.app.tar.gz`; `feed.mjs` lists `darwin-aarch64` behind a switch left off, and Sign and stage gathers only what the switch lets in; the Mac runner seeds a few scenarios and shoots each first screen. The glass needs no `-webkit-` change: the one `backdrop-filter`, the status bar's, has both forms.

### CH-94

- Scope: on a real Mac, the desktop checklist, the keychain prompt, the menu bar, the data folder, and save dialogs; Q-154 and Q-168; the release switch on; the site's macOS download with the System Settings steps (D-APP-175); Settings › Updates against a feed with `darwin-aarch64`.
