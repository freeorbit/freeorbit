# Dealphabet

Dealphabet is a desktop app for leaving a service you depend on, one plugin at a time. The first plugin is De-Google Gmail. It carries one address through the whole move: mail, contacts, and calendar go to a new provider, then each service still tied to Gmail is updated along the way.

The app is a shell. It supplies the catalog, permissions, progress, storage, and an optional assistant. A plugin brings its own screens and its own logic. Progress survives quitting the app. Mail, contacts, the checklist, and any model stay on the machine unless you explicitly send something. Every plugin can be finished with the assistant off and with no model downloaded.

Linux and Windows come first. macOS is later.

There is no application code in this repo yet. Stories and flows are written for the app and for De-Google Gmail. Screen design is in Lunacy and is awaiting review. The stack is chosen: Tauri 2 with a Rust backend and a React UI in TypeScript, with built-in plugins behind a plugin API. See [docs/app/architecture.md](docs/app/architecture.md).

## Docs

The doc index is [docs/README.md](docs/README.md). The problem, goals, and principles are in [docs/app/vision.md](docs/app/vision.md).
