# macOS support

What a macOS release of Freeorbit would take, researched 2026-12-09 from the repo. Nothing here is decided: macOS is later (D-APP-006), and the roadmap lists it under Later. [repo] marks a finding read from the code or docs, [unchecked] one from general knowledge not checked on the web or on a Mac.

Built so far: CH-92 builds the app in CI for Apple Silicon, ad-hoc signed, and pins llama.cpp for it; CH-93 hides the title bar choice, sets macOS 14 as the floor, adds macOS to the feed behind `MACOS_RELEASED`, and shoots four screens on the runner. Notarization is declined (D-APP-175). On 2026-12-09 the runner's screenshot showed the privacy promise in Nebula, with the sky, the system frame, and the menu bar; the rest waits for CH-93 and a Mac (D-APP-173).

## Summary

The app code is close to portable; the work is a Mac to build and test on, a release pipeline for it, and Apple's signing. Two choices decide whether it happens, both the owner's: a Mac to test on, and whether to pay for Apple's notarization.

## Ready, or nearly [repo]

- **The stack.** Tauri, React, and SQLite run on macOS. The Rust code has few platform branches: `cfg(unix)` 12 times, `target_os = "linux"` 5 times, none for macOS but the title bar.
- **The keychain.** `keyring` 4.2 is built with `apple-native-keyring-store` in Cargo.lock, beside the Windows and Secret Service stores.
- **The title bar.** macOS keeps the system's frame on purpose, `cfg!(target_os = "macos")` in `apps/desktop/src-tauri/src/commands/window.rs`, until Q-154 is tested on a Mac.
- **Shortcuts.** The sidebar's toggle already reads Cmd+B on macOS (`apps/desktop/src/shell/useSidebar.ts`).

## Work to do

| Part | What it needs | Where |
| --- | --- | --- |
| Build | A `macos` entry in Build's per-platform matrix, on a macOS runner, since the Linux runner cannot build a Mac app; its artifact `installers-<tag>-macos` is gathered with the others; a `.dmg` and the updater's `.app.tar.gz`, likely one universal build for Apple Silicon and Intel; `dmg` and `app` in `bundle.targets` | `.github/workflows/build.yml`, `tauri.conf.json` [repo] |
| Signing | A Developer ID certificate and notarization in CI, so Gatekeeper opens the app without a warning; an Apple Developer account, about $99 a year | Owner's choice; Windows signing was declined (D-ST-079) [unchecked] |
| Update feed | `darwin-aarch64` and `darwin-x86_64` entries beside `linux-x86_64` and `windows-x86_64`, and the publish tests to match | `tools/release/feed.mjs`, `publish.test.mjs` [repo] |
| Local assistant | A pinned llama.cpp build for macOS, likely Metal; until then a Mac lists no local runner | `crates/core/src/ai/local/catalog.rs` [repo] |
| Title bar | Whether the app's own bar uses Overlay with the traffic lights at the left | Q-154 [repo] |
| Solid panels | Whether they follow the system's reduce-transparency setting | Q-168 [repo] |
| Menu bar | Tauri's default menu shows on macOS: Freeorbit, File, Edit, View, Window, and Help, seen in CH-92's runner screenshot; its items are checked on a Mac | [repo] |
| Linux-only parts | Add to the app menu (APP-48) and the GNOME keychain messages hidden on a Mac; the data folder and save dialogs checked against macOS paths | [repo] |
| Testing | A Mac pass of `docs/app/desktop-checklist.md`, run so far on Linux; a macOS test job in CI. Screen review and media capture run on Linux under Xvfb and would stay there | [repo] |

## Rough size

- **One chunk without a Mac in hand:** the build job, the feed entries, and the llama.cpp pin, tested in CI only.
- **One chunk on a real Mac:** the menu bar, Q-154, Q-168, the Linux-only parts, and the checklist pass.
- **Ongoing:** the yearly Apple account, if notarized, and a macOS build in every release.

## Open before it starts

- A Mac, or a remote one, to test on (Q-154's revisit line).
- Notarize or not: unsigned, every user must get past Gatekeeper by hand, a much higher bar than Windows' SmartScreen [unchecked].
- Universal build, or Apple Silicon only.
