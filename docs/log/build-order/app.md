# App build order

The App area's chunk notes: what a chunk row in the [build order](../build-order.md) holds, in full, while it is still to build. A done chunk keeps a one-line note. Find one with `npx wf doc:find '### <chunk>'`.

## Chunk notes

### CH-47

- LICENSE (GPL-3.0), `LICENSES/` with each text, and COPYING.md mapping folders to licences (D-APP-099). The plugin exception is drafted and marked for a lawyer's wording.
- `license` in every Cargo.toml and package.json, and deny.toml if our crates need it.
- CONTRIBUTING.md with the DCO (D-APP-100), TRADEMARK.md (D-APP-101), SECURITY.md with security@freeorbit.org, a code of conduct, and issue templates.
- FUNDING.yml with GitHub Sponsors, Liberapay, and Ko-fi (D-APP-105), once Ken has the accounts.
- Ken's email out of AGENTS.md and .workflow/config.json, for the noreply address (D-APP-102).

### 19j

- The site repo on GitHub Pages, and DreamHost's records for it: the apex A and AAAA, `www`, and CAA for Let's Encrypt, with DreamHost's own A and AAAA removed (D-APP-107).
- publish.yml writes latest.json to the site after the release's files are up, with full addresses on GitHub Releases.
- `UPDATE_ADDRESS` and the endpoints: freeorbit.org first, then GitHub's releases/latest (D-APP-108). The release notes stop saying a version cannot update itself.
- ImprovMX's MX and SPF records for security@ and hello@ (D-APP-109).
- Closes Q-042, and plans Q-056's update between two real AppImages.

### CH-48

- One script drives the real app through `wf app run` on synthetic scenarios and writes light and dark screenshots and short clips.
- Reruns when the UI changes, so the README, site, and video never show a stale screen.

### CH-49

- Ordered as Jan, Logseq, and LocalSend do: pitch, hero, downloads, why and the privacy promise, features, support, contributing, licence, trademarks.
- Two to four badges, light and dark pictures, and a 1280 by 640 social preview.

### CH-50

- Landing, downloads linking GitHub Releases, privacy ("no trackers"), donate, and short docs.
- Lives in the site repo 19j makes, beside latest.json.

### CH-51

- A muted 20 to 45 second loop near 5 MB for the README and site, and an explainer with captions for YouTube and PeerTube.
- Composer, voice, and music chosen at its Step 3 from the research.

### CH-52

- A Support entry in About; at most one notice a year, never on first run, can be turned off, silent once the user says they gave, decided on the device (D-APP-104).

### CH-53

- The repo goes public after CH-47 to CH-52 and 19j.
- The NLnet Restack application (D-APP-103), and launch posts.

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
