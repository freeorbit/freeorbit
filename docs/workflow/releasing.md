# Releasing

How a version is made, from the version bump to the installers. The design and the reasons are in [architecture.md](../app/architecture.md#releases). Signing and the draft release come with chunk 19d, and publishing to the host with 19e.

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

A pre-release takes the same steps with `0.2.0-rc.1` and the tag `v0.2.0-rc.1`. Its changelog section can stay under Unreleased until the final version.

## Test build

To try the pipeline without a release, start Build by hand from the Actions tab, on any branch. It runs the version check without a tag and keeps the files as `test-installers-<commit>`. A test build is never signed or published.

## What runs where

| Step | Where |
| --- | --- |
| `pnpm check` | This computer, before the tag |
| Version and tag check | Build workflow, and `pnpm check` |
| AppImage and Windows setup | One `ubuntu-24.04` job. The setup is cross-built with `cargo-xwin` |

To repeat the CI build on this computer without installing anything, run it in an Ubuntu 24.04 container with the packages from `.github/workflows/build.yml`. The NSIS step fails on Ubuntu 22.04, see [troubleshooting.md](../log/troubleshooting.md).
