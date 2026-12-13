<p align="center">
  <img src="apps/desktop/src-tauri/icons/128x128.png" width="96" height="96" alt="">
</p>

<h1 align="center">Freeorbit</h1>

<p align="center"><strong>Take your digital life back.</strong><br>
A free desktop app that puts your data and your choices back in your hands.</p>

<p align="center">
  <a href="https://freeorbit.org">Website</a> ·
  <a href="https://freeorbit.org/tour/">Tour</a> ·
  <a href="https://freeorbit.org/docs/">Docs</a> ·
  <a href="https://freeorbit.org/roadmap/">Roadmap</a> ·
  <a href="https://freeorbit.org/download/">Download</a>
</p>

<p align="center">
  <a href="https://github.com/freeorbit/freeorbit/releases/latest"><img src="https://img.shields.io/github/v/release/freeorbit/freeorbit?label=release" alt="Latest release"></a>
  <a href="COPYING.md"><img src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue" alt="Licence: GPL-3.0-or-later"></a>
  <a href="https://github.com/freeorbit/freeorbit/releases"><img src="https://img.shields.io/github/downloads/freeorbit/freeorbit/total" alt="Downloads"></a>
</p>

<p align="center">Free (GPL) · No account · No tracking · Works offline</p>

<p align="center">
  <a href="https://freeorbit.org/#watch"><img src="media/hero-loop.webp" width="800" alt="Freeorbit moving a Gmail archive and every service tied to it, then asking companies what they hold."></a><br>
  <a href="https://freeorbit.org/#watch">Watch the whole move in two minutes</a>
</p>

## Download

| System | Get it |
| --- | --- |
| Linux, 64-bit | The `.AppImage` from the [latest release](https://github.com/freeorbit/freeorbit/releases/latest). Make it executable, then open it. |
| Windows 10 and 11, 64-bit | The `-setup.exe` from the [latest release](https://github.com/freeorbit/freeorbit/releases/latest). |
| macOS 14 Sonoma and later, Apple silicon | The `.dmg` from the [latest release](https://github.com/freeorbit/freeorbit/releases/latest). Drag Freeorbit to Applications. The first time, macOS says it cannot check the app: open System Settings, then Privacy & Security, and choose Open Anyway. |

The app checks for updates only when you allow it, and installs one only when its signature is Freeorbit's.

## Why

Years of email, hundreds of services, and one company holding all of it. Leaving is possible, but it is slow and easy to get wrong, so most people never start.

Freeorbit does the moving with you, one service at a time, on your own computer:

- **Your data stays here.** What a plugin saves stays on this computer, in a folder you can change.
- **It leaves only when you say so.** What you choose to send, such as your mail to your new provider, and a cloud assistant only if you turn one on.
- **No tracking.** The app does not report what you do.
- **No AI needed.** Every plugin works with the assistant off. Turn it on later, with a model on your computer or a cloud one you choose.

## What it does

Each job is a plugin. Two come with the app.

### Uplink: move your email, for Gmail™

Bring in your Gmail from a Google Takeout archive or over IMAP, pick a new provider, and copy your mail, contacts, and calendar to it, or save them as files you import. Gmail is not changed. Then Freeorbit finds the services tied to your old address in your mail, most important first, with a guide where there is one, and keeps track as you go.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="media/uplink-move-dark.png">
  <img src="media/uplink-move-light.png" alt="Uplink's Move page: mail, contacts, and calendar, each with its own step, and the folders to copy.">
</picture>

### Downlink: ask companies what they hold about you

Pick the companies, and Downlink writes each request the law gives you in the EU, the EEA, and the UK, and keeps every deadline. You send each letter yourself.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="media/downlink-request-dark.png">
  <img src="media/downlink-request-light.png" alt="Downlink's Requests page: companies grouped by where each request stands, and a letter being prepared.">
</picture>

Every picture here is the real app on made-up data.

## Supported systems

- Linux, 64-bit, with glibc 2.39 or newer: Ubuntu 24.04, Debian 13, Fedora 40, Linux Mint 22, and later. The app is an AppImage. On an older system it does not start.
- Windows 10 and 11, 64-bit. The installer is not code-signed, so Windows warns about an unknown publisher.
- macOS 14 Sonoma and later, on Apple silicon. The app is not notarized by Apple, so macOS asks you to allow it once. It has not yet been tried on a real Mac.

## Questions

<details>
<summary>Does Freeorbit change or delete my Gmail?</summary>

No. Uplink reads your mail from a Google Takeout archive or over IMAP, and copies it. Gmail is not changed. At the very end, after a final backup, you keep Gmail unused, or Freeorbit opens Google's own page to delete it. Freeorbit deletes nothing itself.

</details>

<details>
<summary>Which provider should I move to?</summary>

Uplink lists the providers side by side: privacy, price, your own domain, encryption, and storage. Nothing is scored. You pick. The [Uplink page](https://freeorbit.org/uplink/) shows the list.

</details>

<details>
<summary>How long does it take?</summary>

Copying takes as long as your mailbox does. Changing your address on each service is the slow part, and it can take days or weeks. Freeorbit keeps your place, so you can quit, restart your computer, and carry on later.

</details>

<details>
<summary>Are my passwords safe?</summary>

Reading Gmail from a Takeout archive needs no password. Copying to your new provider, and telling your contacts, use your new mailbox's password. It and any other password or key stay in your system's own keychain, never in a backup.

</details>

<details>
<summary>Do I need the assistant?</summary>

No. Every plugin works with the assistant off, and it is off until you turn it on. When you do, you choose a model on your computer, one on another computer, or a cloud one. Finding guides with Claude is a separate choice, billed to your own key, within a cap you set.

</details>

More answers are in the [docs](https://freeorbit.org/docs/), and what leaves your computer is on the [privacy page](https://freeorbit.org/privacy/).

## Build from source

You need Rust 1.99 or later, Node 24 or later, pnpm, and the system libraries in [Tauri's prerequisites](https://tauri.app/start/prerequisites/). [tools.md](docs/workflow/tools.md) has the install line for each system, and `pnpm check:tools` says what is missing.

```sh
git clone https://github.com/freeorbit/freeorbit.git
cd freeorbit
pnpm install
pnpm dev
```

`pnpm dev` builds the app and opens it, with its data in your system's app-data folder. [development.md](docs/workflow/development.md) covers the checks, the test data, and adding a plugin.

## Support development

Freeorbit is free and has no ads, no accounts, and no investors. If it helps you, you can help keep it going:

- [GitHub Sponsors](https://github.com/sponsors/ordinarylinuxuser)
- [Liberapay](https://liberapay.com/ordinarylinuxuser)
- [Ko-fi](https://ko-fi.com/ordinarylinuxuser)

## Contributing

Bug reports, ideas, and fixes are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says how, including the sign-off each commit needs. To build and run the app, see [development.md](docs/workflow/development.md). The design and the reasons behind it are in the [docs](docs/README.md).

To report a security problem, follow [SECURITY.md](SECURITY.md) instead of opening an issue.

## Licence

The app and its plugins are under the [GPL-3.0-or-later](LICENSE), with an exception that lets a plugin built on the plugin SDK use any licence. The SDK is MIT or Apache-2.0, the docs and pictures are CC BY-SA 4.0, and the provider and company data is CC0. [COPYING.md](COPYING.md) says which is which.

## Trademarks

Freeorbit's name is covered by [TRADEMARK.md](TRADEMARK.md). Gmail and Google are trademarks of Google LLC. Freeorbit is not made by, or affiliated with, Google.

## AI disclosure

Freeorbit is made with a lot of help from AI. It has one maintainer, and most of its code and docs were written by Claude, Anthropic's coding assistant, from the maintainer's designs and decisions. Every change is checked and approved by a person before it is merged, and the reasons behind each choice are in the [docs](docs/README.md). If that matters to you, now you know.
