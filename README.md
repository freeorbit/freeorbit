# Freeorbit

Freeorbit is a desktop app and plugin ecosystem that puts you in control of your digital life, your data, and your information, one plugin at a time. AI is always optional, and the choices stay yours. The first plugin is Uplink, which moves your email, for Gmail™. It carries one address through the whole move: mail, contacts, and calendar go to a new provider, then each service still tied to Gmail is updated along the way.

The app is a shell. It supplies the catalog, permissions, progress, storage, and an optional assistant. A plugin brings its own screens and its own logic. Progress survives quitting the app. What a plugin saves, and any model, stay on the machine unless you explicitly send something. Every plugin can be finished with the assistant off and with no model downloaded.

Linux and Windows come first. macOS is later.

## Supported systems

- Linux, 64-bit, with glibc 2.39 or newer: Ubuntu 24.04, Debian 13, Fedora 40, Linux Mint 22, and later. The app is an AppImage. On an older system it does not start.
- Windows 10 and 11, 64-bit. The installer is not code-signed, so Windows warns about an unknown publisher.

It is a Tauri 2 app with a Rust backend and a React UI in TypeScript. The Uplink journey, backup and restore, and moving the data folder are built. App updates work against a test feed, and wait for a first release. The optional assistant can use Ollama or a downloaded model, and each plugin has a helper to chat with. Its plugin-specific tools are not built yet. Screen design is HTML frames in [docs/design/frames](docs/design/frames), rendered to PNGs in [docs/design/review](docs/design/review). See [docs/app/architecture.md](docs/app/architecture.md).

## Develop

How to run the app and the checks is in [docs/workflow/development.md](docs/workflow/development.md).

## Docs

The doc index is [docs/README.md](docs/README.md). The problem, goals, and principles are in [docs/app/vision.md](docs/app/vision.md).

## Trademarks

Gmail and Google are trademarks of Google LLC. Freeorbit is not made by, or affiliated with, Google.
