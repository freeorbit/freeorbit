<!-- From the freeorbit-workflow kit's docs/workflow/releasing.md. Change this project's parts in place, between their wf:local lines; change the rest in the kit, then run wf docs sync. -->
# Releasing

How a version is made, from the version bump to a published release.

<!-- wf:local intro -->
The design and the reasons are in [architecture.md](../app/architecture.md#releases). The update host comes with chunk 19j.
<!-- /wf:local intro -->

## Branches

- `main` stays releasable. Work lands on it through pull requests, as in [branches.md](branches.md).
- A release is a tag on `main`: `vX.Y.Z`, or `vX.Y.Z-rc.N` for a pre-release.
- A `release/X.Y` branch is cut from a tag only when a fix must ship while `main` has moved on. The fix reaches both through pull requests.
- When collaborators join, release tags are limited to maintainers.

## Make a release

Run `/release`. The workflow kit's `release` skill walks the steps, through `npx wf release` and `release` in `.workflow/config.json`, and stops for the owner's yes before each push, tag, and workflow run. Only the owner starts it.

<!-- wf:local steps -->
The steps stay here for a release by hand.

1. Start a branch, such as `release/prepare-0-2-0` (a branch name has no dots), and set the version. It goes into every copy and Cargo.lock:

   ```bash
   pnpm release:version set 0.2.0
   ```

2. Rename `## Unreleased` in `CHANGELOG.md` to `## 0.2.0 (YYYY-MM-DD)`, and write what changed for users. Start a new empty `## Unreleased` above it.
3. Run `pnpm release:check check 0.2.0` and `pnpm check --all`. The first checks the tree, the tag and its draft, the notes template, the repo secrets, the review ledger, and for a stable version, its pre-release. The second includes the version check.
4. Commit, and land it through a pull request. Then tag the squashed commit on `main` and push the tag:

   ```bash
   git switch main && git pull --ff-only
   ```

   ```bash
   git tag v0.2.0
   ```

   ```bash
   git push origin v0.2.0
   ```

5. The Build workflow checks that the tag and every copy agree, builds the AppImage and the Windows setup, and keeps them as the artifact `installers-v0.2.0` for 30 days.
6. When Build has passed, start Sign and stage from the Actions tab with the tag, or:

   ```bash
   gh workflow run release.yml -f tag=v0.2.0
   ```

   It signs both installers, checks each signature against the public key, and makes a draft release with the installers, their `.sig` files, `latest.json`, and its notes. A failed run leaves no draft. A tag that already has a release or draft is refused, so delete the old draft to sign again.

   The notes are the changelog section, then the supported systems from `README.md`. While `UPDATE_ADDRESS` in `update.rs` is unset, they also say this version does not update itself.
7. Try the draft's installers. Then start Publish from the Actions tab with the tag, or:

   ```bash
   gh workflow run publish.yml -f tag=v0.2.0
   ```

   It checks that the draft holds both installers, their `.sig` files, `latest.json` for a release and none for a pre-release, and notes that end with the footer from the tag's README and `update.rs`. It downloads the files and checks every signature again.

   Then it publishes the draft. A release becomes GitHub's latest release, and a pre-release never does. Until the update host exists (chunk 19j), no copy updates itself.

A pre-release takes the same steps with `0.2.0-rc.1` and the tag `v0.2.0-rc.1`. Its notes are its own section if there is one, or else Unreleased, and its release page starts with a pre-release banner. Its draft is marked pre-release and has no `latest.json`, so it never reaches the update feed. Publish makes it a GitHub pre-release, installed by hand.
<!-- /wf:local steps -->

## What a release waits on

<!-- wf:local waits -->
The open questions a release still waits on are under "Chunks 19c" in the open questions log: `pnpm doc:find "Chunks 19c" docs/log/open-questions.md`. Examples are the update host, a Windows run, and the rename. A pre-release goes ahead only once the owner accepts each one. A stable version waits until each is resolved.
<!-- /wf:local waits -->

## Versions

`npx wf release next` lists the versions that may follow the newest tag.

- **A pre-release line** starts at `X.Y.Z-rc.1` and counts up. The bump level is chosen when a line starts: below 1.0, minor for new features or anything that breaks, and patch for fixes only.
- **A stable version** only promotes its own line. `0.2.0` needs a published `v0.2.0-rc.N`, and since that tag nothing a build reads may change but the version. Docs, agent files, root Markdown files, and the changelog may change. Anything else needs another pre-release first.

## Release notes

The notes are written for users, in the template at the top of `CHANGELOG.md`. The project's release check fails notes that break it.

- **Order.** A summary of a sentence or two, then `### Before you update`, `### New`, `### Changed`, `### Fixed`, and `### Known issues`.
- **Headings.** One with no entries is left out. At least one entry goes under New, Changed, or Fixed.
- **Entries.** One may start with its area, such as `**Settings:**`. Internal IDs and chunk names stay out.

The `release` skill drafts them. It reads the commits since the last stable tag, looks up the stories they name, keeps only what users see, and shows the owner the draft before it writes it under `## Unreleased`. Each pre-release redrafts the same section, so the stable version's notes cover its whole line.

<!-- wf:local more -->
The release page adds the pre-release banner and the footer. The updater shows the changelog text alone, so the summary comes first.

## The app key

The app key signs every update, and installed copies trust only its public key. It is generated once, on this computer, and never goes in the repo:

```bash
pnpm tauri signer generate -w ~/.tauri/dealphabet-app.key
```

The key was generated before the rename to Freeorbit, so it keeps the name `~/.tauri/dealphabet-app.key`, with `dealphabet-app.key.pub` beside it. Do not rename it.

| Where | Holds |
| --- | --- |
| Repo secret `TAURI_SIGNING_PRIVATE_KEY` | The private key file's text |
| Repo secret `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Its password |
| Repo variable `UPDATE_PUBLIC_KEY` | The `.pub` file's text. Not secret |
| An offline backup the owner keeps | The key file and its password. Losing either strands every installed copy |

Only the Sign step of Sign and stage reads the secrets.

## Test build

To try the pipeline without a release, start Build by hand from the Actions tab, on any branch. It runs the version check without a tag and keeps the files as `test-installers-<commit>`. A test build is never signed or published.

## Build tools

Each download the build relies on is checked against a hash (SEC-042).

- **AppImage tools.** Build fetches AppRun, linuxdeploy, and its AppImage plugin, so the bundler downloads none of them.
  - Each is checked against its SHA-256 in `tools/release/build-tools.txt`, then put in Tauri's tools folder, `~/.cache/tauri`.
  - The plugin is linuxdeploy's `continuous` file, so the check fails when upstream replaces it. Read the new hash from its GitHub release page, or hash it yourself, and update its row.
  - A Tauri CLI update can change the names or versions the bundler looks for. Compare them with `prepare_tools` in its AppImage bundler.
- **Windows SDK and CRT.** `XWIN_SDK_VERSION` and `XWIN_CRT_VERSION` in `build.yml` fix the versions and name the cache. xwin checks each package it downloads against the hash in Microsoft's manifest, and the build trusts that. To move to a newer SDK or CRT, change the version. The next build downloads it fresh.
- **NSIS plugins.** Tauri checks `nsis_tauri_utils.dll` against a hash of its own.

## What runs where

| Step | Where |
| --- | --- |
| `pnpm release:check` and `pnpm check --all` | This computer, before the tag |
| Version and tag check | Build workflow, and `pnpm check` |
| AppImage and Windows setup | Build: one `ubuntu-24.04` job. The setup is cross-built with `cargo-xwin` |
| Signing, the signature check, and the draft | Sign and stage, started by hand |
| The draft check, and publishing | Publish, started by hand |

To repeat the CI build on this computer without installing anything, run it in an Ubuntu 24.04 container with the packages from `.github/workflows/build.yml`. The NSIS step fails on Ubuntu 22.04, see [troubleshooting.md](../log/troubleshooting.md).
<!-- /wf:local more -->
