---
layout: ../../layouts/Doc.astro
title: Your data
description: Where Freeorbit keeps your data, how to back it up and restore it, move it, and delete it.
order: 4
---

Everything a plugin saves stays in one folder on this computer. Your passwords and keys stay in your system's keychain, never in that folder or in a backup.

## Where it is kept

Settings, under Data, shows the folder in plain text. The default works without you choosing one.

## Back up and restore

- **Back up now** writes one file, encrypted with a passphrase of at least 12 characters. It holds every plugin's progress and your settings, but no passwords or keys: after a restore, the app lists each key to connect again.
- **Restore** a backup on a new computer, or after a disk fails, and every journey opens at the step it was on.

Keep the passphrase somewhere safe. Without it, the backup cannot be opened.

## Move the folder

Choose another folder, such as one on a bigger disk, and Freeorbit copies your data there. A folder that already holds other files is refused, unless it is a Freeorbit data folder, which you can choose to use. If the app stops during the copy, it keeps using the old folder. If the folder is missing when the app opens, as on an unplugged disk, it says so rather than starting empty.

## Delete a plugin's data

In the catalog, a plugin can be turned off, which keeps its data, or uninstalled, keeping or deleting its data. Delete its data on purpose, and the app first lists what will go. Nothing outside this computer changes.
