---
layout: ../../layouts/Doc.astro
title: Getting started
description: Install Freeorbit on Linux, Windows, or macOS, open it, and read its first screen.
order: 1
---

Freeorbit is free, needs no account, and works offline. It runs on 64-bit Linux, on Windows 10 and 11, and on macOS 14 and later with Apple silicon.

## Install it

- **Linux.** Download the `.AppImage` from the [Download page](/download/), make it executable, and open it. It needs glibc 2.39 or newer: Ubuntu 24.04, Debian 13, Fedora 40, Linux Mint 22, or later. To uninstall, remove your saved sign-ins in Settings, Data, and the app menu entry in Settings, General if you added it, then delete the AppImage. Your data stays in its folder until you delete it; Settings, Data shows where.
- **Windows.** Download the `-setup.exe`, open it, and follow the installer. It is not code-signed yet, so Windows warns about an unknown publisher: choose **More info**, then **Run anyway**. To uninstall, remove your saved sign-ins in Settings, Data, then use Apps, Freeorbit, Uninstall. To remove your data too, tick **Delete the application data** in the uninstaller. A data folder you moved in Settings stays: delete it yourself, from where Settings, Data shows.
- **macOS.** Download the `.dmg`, open it, and drag Freeorbit to Applications. It is not notarized by Apple yet, so the first time, macOS says it cannot check the app: open **System Settings**, then **Privacy & Security**, and choose **Open Anyway**. To uninstall, remove your saved sign-ins in Settings, Data, then drag Freeorbit from Applications to the Bin. Your data stays in its folder until you delete it; Settings, Data shows where.

## The first screen

The first time it opens, Freeorbit says what it does with your data: it stays on this computer, it leaves only when you say so, there is no tracking, and no assistant is needed. Read it, then continue to the catalog.

![Freeorbit's first screen: your data stays on this computer, leaves only when you say so, no tracking, and no AI needed.](../../../../media/first-run-dark.png)

## Pick a plugin

Each job in Freeorbit is a plugin. The catalog lists them, and before you install one it shows what it will use, where it connects, and which tools it can use. Installed plugins appear in the sidebar.

![The catalog: Uplink installed, with what it will use, and Downlink ready to install.](../../../../media/catalog-dark.png)

## Stop, and come back

You can quit at any point. Freeorbit keeps your place, and the next time it opens it offers to take you back to the step you left. In Settings, under General, you can have it resume without asking, or always open the catalog.

Next: [your first move with Uplink](/docs/uplink/), or [asking with Downlink](/docs/downlink/).
