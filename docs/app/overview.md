# Freeorbit app

The desktop shell that hosts the plugins. It holds the catalog, permissions, each plugin's workspace and progress, storage, settings, updates and backups, and an optional assistant. The plugins, such as [Uplink](../plugins/uplink/overview.md) and [Downlink](../plugins/downlink/overview.md), bring their own screens and logic. Why the app exists is in [vision.md](vision.md).

Story prefix: `APP-`. Stories are in [user-stories.md](user-stories.md), and flows are in [user-flows.md](user-flows.md).

## Purpose

One place where a person takes control of their digital life, one plugin per job, with progress kept over days or weeks. The app keeps every plugin to the same promises: data stays on the machine, permissions are shown and approved at install, and AI is never needed to finish a journey.

## Who it is for

The everyday user in [personas](personas.md), on the default path. The power user gets Advanced options, such as a storage location, an Ollama on another computer, a cloud model, and tool servers of their own. The maintainer builds, signs, and serves releases.

## Parts

| Part | What the user does there |
| --- | --- |
| First run | Reads the privacy promise, and starts with AI off |
| Plugin catalog | Browses, installs after reviewing permissions, updates, disables, uninstalls, and deletes a plugin's data |
| Plugin workspace | Starts, pauses, and resumes a journey, reads step help and guides, and hands a list from one plugin to another |
| AI assistant | Turns AI on, downloads a local model or connects a cloud one, and chats beside a plugin |
| Settings | AI, storage location, Advanced, and appearance |
| Updates and backup | Updates the app, and backs up and recovers on a fresh install |
| Releases | The maintainer builds, signs, stages, and serves a version |

## What comes in from outside

The plugin catalog and its pictures, a plugin's install lines, a model file, a cloud model's or local server's replies, a tool server's replies, guide text, the update feed, a backup file, and community looks and themes. Each one is outside input: it is shown or checked, never obeyed.
