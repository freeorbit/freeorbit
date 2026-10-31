# Dealphabet

Dealphabet is a desktop app for leaving a service you depend on, one plugin at a time. The first plugin is De-Google Gmail. It carries one address through the whole move: mail, contacts, and calendar go to a new provider, then each service still tied to Gmail is updated along the way.

The app is a shell. It supplies the catalog, permissions, progress, storage, and an optional assistant. A plugin brings its own screens and its own logic. Progress survives quitting the app. What a plugin saves, and any model, stay on the machine unless you explicitly send something. Every plugin can be finished with the assistant off and with no model downloaded.

Linux and Windows come first. macOS is later.

It is a Tauri 2 app with a Rust backend and a React UI in TypeScript. The De-Google Gmail journey, backup and restore, and moving the data folder are built. App updates work against a test feed, and wait for a first release. The optional assistant can use Ollama or a downloaded model, and each plugin has a helper to chat with. Its plugin-specific tools are not built yet. Screen design is HTML frames in [docs/design/frames](docs/design/frames), rendered to PNGs in [docs/design/review](docs/design/review). See [docs/app/architecture.md](docs/app/architecture.md).

## Develop

How to run the app and the checks is in [docs/workflow/development.md](docs/workflow/development.md).

## Docs

The doc index is [docs/README.md](docs/README.md). The problem, goals, and principles are in [docs/app/vision.md](docs/app/vision.md).
