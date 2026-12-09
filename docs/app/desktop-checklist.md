# Desktop checklist: GNOME and Windows

A one-time hands-on pass before the first public release (CH-53), on the two desktops the app has never run on: GNOME and Windows. It checks how the installed app behaves there, which CI cannot see.

Nothing in CI runs on Windows: the setup is cross-built on Linux and has never been started there (Q-058), so this pass is the only check that it installs and runs (D-APP-150).

## The two machines

Build Windows on the host, beside the development VM, not inside it: a nested Windows VM is slow and needs about 64 GB of disk. GNOME's live session runs nested well enough, as the GNOME results say.

| Machine | Why this one | Get it |
| --- | --- | --- |
| Ubuntu 24.04, GNOME on Wayland | GNOME, and the lowest glibc the AppImage supports (2.39) | The desktop ISO from ubuntu.com, booted with Try Ubuntu: no install is needed |
| Windows 11 | The setup's own system | Microsoft's free 90-day evaluation ISO, from its Evaluation Center |

GNOME Boxes or virt-manager runs both. Give each 4 GB of memory and 2 cores.

- **The live session is enough for GNOME.** It is a fresh Ubuntu, so it also shows whether the AppImage needs `libfuse2t64`. Every check restarts the app, not the machine, so nothing is lost before the pass ends; the session is gone at shutdown.
- **Not a container.** Distrobox or Toolbx runs Ubuntu's libraries inside the host's own desktop, so the title bar, keyring, file picker, and motion setting would be the host's, not GNOME's.

## What to take in

Only synthetic data, as [test-data-process.md](../workflow/test-data-process.md) says: no real mailbox, address, or account.

- **The installers** from a test build: run `build.yml` by hand on the branch, then download its `test-installers-<commit>-linux` or `-windows` artifact.
- **A test Takeout archive**, made on the development VM, then copied in:

```bash
cargo run -p freeorbit-testdata -- generate uplink d27-small --format zip --out target/testdata/uplink/d27-small.zip
```

## The checks

Do each on both machines unless a row names one. Note anything that differs as a line in the troubleshooting log, or a question in the open questions log.

### Install and first launch

| Check | It passes when |
| --- | --- |
| Ubuntu: start the AppImage | It starts. If it says FUSE is missing, `sudo apt install libfuse2t64` fixes it, and the download page needs to say so |
| Windows: run the setup | SmartScreen warns of an unknown publisher (the setup is not code-signed); More info, Run anyway installs it. Note whether it asks for admin rights, and where it installs |
| First launch | The privacy promise, then the setup (APP-46); no network call unless update checks are turned on |
| The setup's Look step | Freeorbit and Breeze both apply at once; light and dark; each accent |
| The setup's Comfort step | Text size and density apply; Reduce motion follows the system's own setting until changed |

### The window

| Check | It passes when |
| --- | --- |
| Freeorbit's own title bar | Minimize, maximize, and close work; dragging the header moves the window; a double-click maximizes |
| GNOME: the system title bar | With Use the system title bar on and a restart, GNOME draws its own frame, and nothing is drawn twice |
| Windows: snapping | Dragging to an edge snaps; Win+arrow keys move it (Q-153 asks about the Snap Layouts menu) |
| The smallest window, 800 by 560 | Every screen fits, as APP-25 says |
| The sidebar | Ctrl+B and F9 fold it to its rail and back |

### Data, files, and passwords

| Check | It passes when |
| --- | --- |
| Uplink: read the test archive | Prepare reads `d27-small.zip` through the system's file picker, and shows its counts |
| Uplink: save as files | Move saves the mail, contacts, and calendar as files, and they open |
| A password | Saving one puts it in GNOME Keyring or Windows Credential Manager, under a Freeorbit name; it survives a restart |
| Back up, then restore | A backup with a passphrase, then Restore from it on a fresh install, brings the setup's choices back and skips the setup |
| Move the data folder | Data, Change, to another folder: the app restarts and opens there. On Windows this is the rename an open file can refuse (Q-055) |
| Open a link | About's links and the support links open the system's browser |

### Updates and the assistant

| Check | It passes when |
| --- | --- |
| Turn on update checks | Settings, Updates, Check now answers; with checks off, the app makes no call |
| The assistant | Settings, Assistant: turning it on offers models; a small one downloads and answers (Q-060). A model bigger than the free space is warned about |

### Leave

| Check | It passes when |
| --- | --- |
| Uninstall | Windows: Apps, Freeorbit, Uninstall removes the program. Ubuntu: deleting the AppImage is the whole uninstall |
| The data | Note whether the data folder is kept after uninstalling, and whether anything says so |

## After the pass

Each check is done or noted. Q-055, Q-058, and Q-060 get their answers in the open questions log, and anything that needs changing becomes a chunk before CH-53.

## Results

### Windows, 2026-12-01

rc.6 (`test-installers-15f54e7d`) on Windows 11 Pro 10.0.26200 in a VM. Every check passed but these:

| Check | What happened | Where it went |
| --- | --- | --- |
| Uplink: read the test archive | Passed from D:; from a virtiofs drive the pick failed and blamed the data folder | Fixed; troubleshooting log |
| The data after uninstall | Both data folders removed; the Claude key stayed in Credential Manager | D-APP-153, CH-72 |
| Turn on update checks | Blocked: no public feed yet | Recheck after the first public release (Q-056) |
| The setup's Look and Comfort steps, SmartScreen, a quiet network | Not recorded | The next Windows install |

- **Install.** Per user, with no admin rights, in `%LOCALAPPDATA%\Freeorbit`, with Start menu and Desktop shortcuts. The data is in `%APPDATA%\org.freeorbit.desktop`, and the webview's in `%LOCALAPPDATA%\org.freeorbit.desktop`.
- **Answered.** Q-055 and Q-058's install half are resolved, and Q-060 on the processor. Q-153, Snap Layouts, is still open.
- **Left alone.** The uninstall entry keeps `InstallLocation` in quotes, as Tauri's installer writes it; nothing has tripped over it.

### GNOME, 2026-12-01

rc.6 (`Freeorbit_0.1.0-rc.6_amd64.AppImage`) on Ubuntu 24.04.5.1, GNOME on X11, in the Try Ubuntu live session; with no GPU, Ubuntu falls back to Xorg, so Wayland is unchecked. It ran nested in the development VM under KVM, with 4 cores and 6 GB, driven through QEMU's control socket. Every check passed but these:

| Check | What happened | Where it went |
| --- | --- | --- |
| Back up, then restore | The save dialog opened in the AppImage's read-only mount.<br>• Save there failed, blaming the data folder and disk room<br>• Saved to Home, the backup and a fresh restore both passed | Needs a chunk before CH-53; troubleshooting log |
| The setup's Comfort step | Reduce motion stayed Off with GNOME's animations off, even after a restart | Q-158 |
| A password | The live session has no login keyring, so saving a key said "The system keychain could not be reached". Asking GNOME to create one crashed its keyring daemon | Q-159; troubleshooting log |
| Uplink: save as files | Not run: Move needs a new account at a provider, and the VM had no stand-in | The next pass with a stand-in account |
| The smallest window, 800 by 560 | Not run: resizing through the nested VM moved the window instead | Screen review covers 800 by 560 |
| The assistant | Models offered, and the 5.2 GB one warned about both memory and free space. No model was downloaded | Q-060 |
| Turn on update checks | Check now said it could not reach the update server: no public feed yet | Recheck after the first public release (Q-056) |

- **Install.** The AppImage started on a fresh Ubuntu with nothing installed: no `libfuse2t64` needed. The dock and the overview show a generic gear for it, as AppImages without desktop integration do.
- **Window.** The app's own title bar minimizes, maximizes, restores, drags, and maximizes on a double-click. With Use the system title bar on, GNOME draws its frame and nothing is drawn twice. Ctrl+B and F9 fold the sidebar.
- **Files and links.** Prepare read `d27-small.zip` through GNOME's file picker: 619 messages and about 40 services. About's freeorbit.org link opened Firefox. Moving the data folder to Documents restarted the app there.
- **Network.** With update checks off, the app had no open connection after setup.
- **Leave.** Deleting the AppImage is the whole uninstall: no menu entry and no mount stays. The data stays, in the moved folder and in `~/.local/share/org.freeorbit.desktop`, and nothing says so. After a clean close, `app.sqlite-wal` and `app.sqlite-shm` were still in the data folder.
- **A crash dialog.** Ubuntu reported WebKitNetworkProcess and WebKitWebProcess crashing with SIGBUS once, after the app's AppImage process was killed from a terminal. Restart now, a restore, a folder move, and a clean close did not bring it back. The troubleshooting log has it.
- **Nested GNOME.** A GNOME pass runs inside the development VM, unlike Windows: the live session needs no disk image, only the 6.5 GB ISO. It runs GNOME on X11, so a Wayland check needs a real install or a VM with a GPU.

### GNOME, CH-73 recheck, 2026-12-02

A test build of CH-73 (`test-installers-52987536`) in the same live session, on X11.

| Check | What happened |
| --- | --- |
| Back up | The save dialog opens in Documents. Saving in `/usr` says the backup could not be saved there, and to choose a folder you can write to |
| A password | With a login keyring unlocked, as an installed Ubuntu has, the key is saved as `keyring:cloud_api_key@freeorbit.app`. Locked, GNOME asks to unlock once, and the app says what to do (Q-159) |
| App menu (APP-48) | Add, Update after moving the AppImage, and Remove each did what its frame shows. While added, GNOME's search and dock show Freeorbit's icon |
| Reduce motion | Ubuntu's own Yelp also keeps GTK's Animations on with GNOME's off, so on X11 the setting reaches no GTK3 app (Q-158) |
| Quit | No `app.sqlite-wal` or `-shm` is left after a clean close |

