---
layout: ../../layouts/Doc.astro
title: Troubleshooting
description: What to do when Freeorbit does not start, Windows or macOS warns about it, or a copy stops.
order: 7
---

## The app does not start on Linux

Freeorbit needs glibc 2.39 or newer: Ubuntu 24.04, Debian 13, Fedora 40, Linux Mint 22, or later. On an older system, the AppImage does not start. Check that the file is allowed to run as a program.

## Windows warns about an unknown publisher

The installer is not code-signed yet. Choose **More info**, then **Run anyway**. Download it only from the [Download page](/download/) or the project's GitHub releases.

## macOS says it cannot check the app

The Mac app is not notarized by Apple yet. Open **System Settings**, then **Privacy & Security**, and choose **Open Anyway**; macOS asks only the first time. Freeorbit runs only on a Mac with Apple silicon, on macOS 14 Sonoma or later.

## A copy stopped partway

Folders that finished stay copied. A folder that failed says why, with **Retry**, which copies only what is missing. A message the server turned away is counted, and tried again on retry.

## My data folder is missing

If the folder you chose is not there when the app opens, such as an unplugged disk, Freeorbit says so and does not start empty. Plug the disk back in, or choose the folder again.

## Something else

Search the [open issues](https://github.com/freeorbit/freeorbit/issues), or open one: say what you did, what you saw, and what you expected. Never put a real mailbox, address, or account in a report. For a security problem, write to security@freeorbit.org instead.
