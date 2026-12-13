<!-- From the freeorbit-workflow kit's docs/workflow/releasing.md. Change this project's parts in place, between their wf:local lines; change the rest in the kit, then run wf docs sync. -->
# Releasing

How a version is made, from the version bump to a published release.

<!-- wf:local intro -->
The design and the reasons are in [architecture.md](../app/architecture.md#releases). The update feed is on freeorbit.org, set up below under [The update host](#the-update-host).
<!-- /wf:local intro -->

## Branches

- `main` stays releasable. Work lands on it through pull requests, as in [branches.md](branches.md).
- A release is a tag on `main`: `vX.Y.Z`, or `vX.Y.Z-rc.N` for a pre-release.
- A `release/X.Y` branch is cut from a tag only when a fix must ship while `main` has moved on. The fix reaches both through pull requests.
- When collaborators join, release tags are limited to maintainers.

## Make a release

Run `/release`. The workflow kit's `release` skill walks the steps, through `npx wf release` and `release` in `.workflow/config.json`, and stops for the releaser's yes before each push, tag, and workflow run.

- **The releaser** holds the role in `decisions.release`, the owner unless the project names another, such as the developer. `npx wf roles` says who that is. Only the releaser starts the skill.
- **The steps.** Choose the version, check, prepare the version and notes in a pull request, then tag. The project's workflows in `release.workflows` follow: build, on the tag push; sign, which signs the build and stages a draft; and publish.
- **Prepare or not.** `release.prepare` says which kinds go through the prepare pull request: `preRelease` and `stable`, both `true` by default. A kind set to `false` is verified on an up-to-date `main` and tagged from it, with no `set` and no change to the version in the project's files. Its notes go on the tag's GitHub Release.
- **Checks for an unprepared kind.** The project's `check` and `verify` must accept it with no notes in the changelog, at most a WARN, and with the files' version not matching its tag.
- **The full check.** The skill runs `npx wf check --all --fresh`, which runs every step, the slow ones and those limited by `paths` too, and none from a pass it remembers.
- **Steps a project lacks.** A project without one of those workflows, such as a web app with no installers, leaves it `""`. The skill skips that step and says so.
- **After the tag.** The runbook, `release.doc`, names what comes next, such as "deploy the tag with deploy-dev". The skill offers it, and runs it on its own yes.

<!-- wf:local steps -->
The steps stay here for a release by hand.

1. Start a branch, such as `release/prepare-0-2-0` (a branch name has no dots), and set the version. It goes into every copy and Cargo.lock:

   ```bash
   pnpm release:version set 0.2.0
   ```

2. Check Uplink's shipped guides first, in a developer build:

   ```bash
   pnpm try gmail-catalog-authoring
   ```

   Run Check existing over the guides it lists, which are those older than 12 months or flagged. Fix or remove each one that changed, through Review and Ship many, so no stale guide ships (D-GM-229). Land the fixes in their own pull request.
3. Rename `## Unreleased` in `CHANGELOG.md` to `## 0.2.0 (YYYY-MM-DD)`, and write what changed for users. Start a new empty `## Unreleased` above it.
4. Run `pnpm release:check check 0.2.0` and `pnpm check --all --fresh`. The first checks the tree, the tag and its draft, the notes template, the repo secrets, the review ledger, and for a stable version, its pre-release. The second includes the version check, and `--fresh` runs every step again, never one from a remembered pass.
5. Commit, and land it through a pull request. Then tag the squashed commit on `main` and push the tag:

   ```bash
   git switch main && git pull --ff-only
   ```

   ```bash
   git tag v0.2.0
   ```

   ```bash
   git push origin v0.2.0
   ```

6. The Build workflow checks that the tag and every copy agree, builds the AppImage, the Windows setup, and the Mac app in three jobs side by side, and keeps each as its own artifact, such as `installers-v0.2.0-linux`, for 30 days.
7. When Build has passed, start Sign and stage from the Actions tab with the tag, or:

   ```bash
   gh workflow run release.yml -f tag=v0.2.0
   ```

   It signs the installers, checks each signature against the public key, and makes a draft release with the installers, their `.sig` files, the Mac disk image, `latest.json`, and its notes. A failed run leaves no draft. A tag that already has a release or draft is refused, so delete the old draft to sign again.

   The notes are the changelog section, then the supported systems from `README.md`. While `UPDATE_ADDRESS` in `update.rs` is unset, they also say this version does not update itself.
8. Try the draft's installers. Then start Publish from the Actions tab with the tag, or:

   ```bash
   gh workflow run publish.yml -f tag=v0.2.0
   ```

   It checks that the draft holds each installer, their `.sig` files, the Mac disk image, `latest.json` for a release and none for a pre-release, and notes that end with the footer from the tag's README and `update.rs`. It downloads the files and checks every signature again.

   Then it publishes the draft. A release becomes GitHub's latest release, and a pre-release never does. A release's `latest.json` then goes to `app/latest.json` in the site repo, and freeorbit.org serves it once Pages rebuilds, in a minute or two. Installed copies find it there, or on GitHub's latest release.

A pre-release takes the same steps with `0.2.0-rc.1` and the tag `v0.2.0-rc.1`. Its notes are its own section if there is one, or else Unreleased, and its release page starts with a pre-release banner. Its draft is marked pre-release and has no `latest.json`, so it never reaches the update feed. Publish makes it a GitHub pre-release, installed by hand.
<!-- /wf:local steps -->

## What a release waits on

<!-- wf:local waits -->
The open questions a release still waits on are in the open questions log, such as an update between two real versions, or a Windows or macOS run:

- Those under "19j: Update host": `npx wf doc:find "19j" docs/log/open-questions.md`.
- Those whose Revisit when names a published release: `grep -n "published" docs/log/open-questions.md`.

A pre-release goes ahead only once the owner accepts each one. A stable version waits until each is resolved.
<!-- /wf:local waits -->

## Versions

`npx wf release next` lists the versions that may follow the newest tag.

- **The kit's own.** A project with no `release.commands.next` gets one that reads the tags by `release.tagPrefix` and `release.preRelease`. It lists the next pre-release and the stable version of each open line, then a new patch, minor, and major line from the newest tag.
- **An open line** has a pre-release newer than the last stable version, and no stable version of its own.
- **A pre-release line** starts at `X.Y.Z-rc.1` and counts up. The bump level is chosen when a line starts: below 1.0, minor for new features or anything that breaks, and patch for fixes only.
- **A stable version** only promotes its own line. `0.2.0` needs a released `v0.2.0-rc.N`, and since that tag nothing a build reads may change but the version. Docs, agent files, root Markdown files, and the changelog may change. Anything else needs another pre-release first.

## Release notes

The notes are written for users, in the template at the top of the changelog `release.changelog` names. Where they go is `release.notes`:

- **`"changelog"`,** the default. A prepared kind's notes go under `## Unreleased` in the prepare pull request, and the project's release check fails notes that break the template.
- **`"github"`.** Every release's notes go on its tag's GitHub Release, published after the tag on the releaser's yes, and the changelog is not touched. The project's check passes without them.
- **An unprepared kind** puts its notes on the GitHub Release in either mode.

The notes follow the template wherever they go:


- **Order.** A summary of a sentence or two, then `### Before you update`, `### New`, `### Changed`, `### Fixed`, and `### Known issues`.
- **Headings.** One with no entries is left out. At least one entry goes under New, Changed, or Fixed.
- **Entries.** One may start with its area, such as `**Settings:**`. Internal IDs and chunk names stay out.

The `release` skill drafts them the same way in each mode. It reads the commits since the last stable tag, looks up the stories they name, keeps only what users see, and shows the releaser the whole draft before it writes or publishes it. Each pre-release redrafts the line's notes, so the stable version's notes cover its whole line.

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
| Repo variable `UPDATE_PUBLIC_KEY` | The `.pub` file's text. Not secret. `update.rs` holds the same text |
| Repo secret `SITE_DEPLOY_KEY` | The site deploy key's private half, from `~/.ssh/freeorbit-site-deploy`. Only Publish's last step reads it |
| An offline backup the owner keeps | The key file and its password. Losing either strands every installed copy |

Only the Sign step of Sign and stage reads the secrets.

## The update host

freeorbit.org is served by GitHub Pages from the public repo `freeorbit/freeorbit.github.io` (D-APP-107, D-APP-114). It holds a placeholder page and the update feed, `app/latest.json`, which only Publish writes. The installers stay on GitHub Releases.

**The deploy key.** Publish pushes the feed with an SSH key that can write to the site repo and nothing else. A new org refuses deploy keys, so an owner first enables them under the freeorbit org's Settings, Member privileges, Deploy keys.

Then make the key once, on this computer. Both halves are kept in `~/.ssh/freeorbit-site-deploy` and `.pub`, never in the repo:

```bash
ssh-keygen -t ed25519 -N "" -C "freeorbit publish" -f ~/.ssh/freeorbit-site-deploy
gh repo deploy-key add ~/.ssh/freeorbit-site-deploy.pub --repo freeorbit/freeorbit.github.io --title "Publish (freeorbit/freeorbit)" --allow-write
gh secret set SITE_DEPLOY_KEY --repo freeorbit/freeorbit < ~/.ssh/freeorbit-site-deploy
```

A lost key is replaced the same way, after deleting the old one under the site repo's Settings, then Deploy keys.

**DNS at DreamHost.** freeorbit.org's records, with DreamHost's own A and AAAA for the apex removed:

| Name | Type | Value |
| --- | --- | --- |
| `freeorbit.org` | A | `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153`, one record each |
| `freeorbit.org` | AAAA | `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153`, `2606:50c0:8003::153`, one record each |
| `www.freeorbit.org` | CNAME | `freeorbit.github.io` |
| `freeorbit.org` | CAA | `0 issue "letsencrypt.org"` |
| `_github-pages-challenge-freeorbit.freeorbit.org` | TXT | the value GitHub gives under the freeorbit org's Settings, then Pages, Add a domain |
| `freeorbit.org` | MX | `mx1.improvmx.com` priority 10, `mx2.improvmx.com` priority 20 |
| `freeorbit.org` | TXT | `v=spf1 include:spf.improvmx.com ~all` |

The TXT challenge verifies the domain for the org, so no one else's Pages site can claim it. Once the A records resolve and GitHub has issued the certificate, tick Enforce HTTPS in the site repo's Pages settings.

**Email.** ImprovMX's free plan forwards `security@` and `hello@freeorbit.org` to Ken's Gmail, through the MX and SPF records above. Ken replies from them with Gmail's Send mail as, through `smtp.gmail.com` and an app password (D-APP-115).

## Test build

To try the pipeline without a release, start Build by hand from the Actions tab, on any branch. It runs the version check without a tag and keeps the files as `test-installers-<commit>-linux` and `test-installers-<commit>-windows`. A test build is never signed or published.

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
| `pnpm release:check` and `pnpm check --all --fresh` | This computer, before the tag |
| Version and tag check | Build workflow, and `pnpm check` |
| AppImage and Windows setup | Build: one `ubuntu-24.04` job per platform, side by side. The setup is cross-built with `cargo-xwin` |
| macOS app | Build: a `macos-15` job, Apple Silicon only, ad-hoc signed and not notarized (D-APP-175)<br>• a disk image for people and a packed app for the updater (D-APP-179)<br>• opened on a fresh install and three scenarios, with a screenshot each<br>• may fail without failing Build, but then Sign and stage refuses the tag<br>• in every release while `MACOS_RELEASED` in `feed.mjs` is on (D-APP-181) |
| Signing, the signature check, and the draft | Sign and stage, started by hand |
| The draft check, and publishing | Publish, started by hand |

To repeat the CI build on this computer without installing anything, run it in an Ubuntu 24.04 container with the packages from `.github/workflows/build.yml`. The NSIS step fails on Ubuntu 22.04, see [troubleshooting.md](../log/troubleshooting.md).
<!-- /wf:local more -->
