# Releasing

How a version is made, from the version bump to a signed draft release. The design and the reasons are in [architecture.md](../app/architecture.md#releases). Publishing to the host comes with chunk 19e.

## Branches

- `main` stays releasable. Work lands on it from short branches or worktrees.
- A release is a tag on `main`: `vX.Y.Z`, or `vX.Y.Z-rc.N` for a pre-release.
- A `release/X.Y` branch is cut from a tag only when a fix must ship while `main` has moved on. The fix goes to `main` too.
- When collaborators join, `main` gets protection: changes through pull requests with a review and a required check run, and release tags limited to maintainers.

## Make a release

1. Set the version. It goes into every copy and Cargo.lock:

   ```bash
   pnpm release:version set 0.2.0
   ```

2. Rename `## Unreleased` in `CHANGELOG.md` to `## 0.2.0 (YYYY-MM-DD)`, and write what changed for users. Start a new empty `## Unreleased` above it.
3. Run `pnpm check`. It includes the version check.
4. Commit, then tag and push the tag:

   ```bash
   git tag v0.2.0
   ```

   ```bash
   git push origin main v0.2.0
   ```

5. The Build workflow checks that the tag and every copy agree, builds the AppImage and the Windows setup, and keeps them as the artifact `installers-v0.2.0` for 30 days.
6. When Build has passed, start Sign and stage from the Actions tab with the tag, or:

   ```bash
   gh workflow run release.yml -f tag=v0.2.0
   ```

   It signs both installers, checks each signature against the public key, and makes a draft release with the installers, their `.sig` files, `latest.json`, and the changelog section as its notes. A failed run leaves no draft. A tag that already has a release or draft is refused, so delete the old draft to sign again.
7. Try the draft's installers, then publish (chunk 19e).

A pre-release takes the same steps with `0.2.0-rc.1` and the tag `v0.2.0-rc.1`. Its notes are its own section if there is one, or else Unreleased. Its draft is marked pre-release and has no `latest.json`, so it never reaches the update feed. It is installed by hand from the draft or the published GitHub pre-release.

## The app key

The app key signs every update, and installed copies trust only its public key. It is generated once, on this computer, and never goes in the repo:

```bash
pnpm tauri signer generate -w ~/.tauri/dealphabet-app.key
```

| Where | Holds |
| --- | --- |
| Repo secret `TAURI_SIGNING_PRIVATE_KEY` | The private key file's text |
| Repo secret `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Its password |
| Repo variable `UPDATE_PUBLIC_KEY` | The `.pub` file's text. Not secret |
| An offline backup Ken keeps | The key file and its password. Losing either strands every installed copy |

Only the Sign step of Sign and stage reads the secrets.

## Test build

To try the pipeline without a release, start Build by hand from the Actions tab, on any branch. It runs the version check without a tag and keeps the files as `test-installers-<commit>`. A test build is never signed or published.

## Build tools

The build downloads nothing it has not checked (SEC-042).

- **AppImage tools.** Build fetches AppRun, linuxdeploy, and its AppImage plugin, checks each against its SHA-256 in `tools/release/build-tools.txt`, and puts them in Tauri's tools folder, `~/.cache/tauri`, so the bundler downloads none of them. The plugin is linuxdeploy's `continuous` file, so when upstream replaces it the check fails. Read the new file's hash from its GitHub release page, or hash it yourself, and update its row. A Tauri CLI update can change the names or versions the bundler looks for: compare them with `prepare_tools` in its AppImage bundler.
- **Windows SDK and CRT.** `XWIN_SDK_VERSION` and `XWIN_CRT_VERSION` in `build.yml` fix the versions, and `XWIN_TREE_SHA256` is a hash of the unpacked files, checked after the Windows build on every run, cache hits included. To move to a newer SDK or CRT, change the version, empty `XWIN_TREE_SHA256`, run a test build, and record the hash it prints. A tag build with no hash stops.
- **NSIS plugins.** Tauri checks `nsis_tauri_utils.dll` against a hash of its own.

## What runs where

| Step | Where |
| --- | --- |
| `pnpm check` | This computer, before the tag |
| Version and tag check | Build workflow, and `pnpm check` |
| AppImage and Windows setup | Build: one `ubuntu-24.04` job. The setup is cross-built with `cargo-xwin` |
| Signing, the signature check, and the draft | Sign and stage, started by hand |

To repeat the CI build on this computer without installing anything, run it in an Ubuntu 24.04 container with the packages from `.github/workflows/build.yml`. The NSIS step fails on Ubuntu 22.04, see [troubleshooting.md](../log/troubleshooting.md).
