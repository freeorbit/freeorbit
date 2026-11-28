# Title bar: research

Research for drawing the app's own title bar, as Steam and VS Code do, 2026-11-29 (CH-59). The decision is D-DS-173: both looks draw their own, with a setting for the system's. CH-61 builds it.

## How Tauri 2 does it

- Set `decorations: false`, draw the bar in HTML, and wire the buttons to `minimize()`, `toggleMaximize()`, and `close()` ([Tauri](https://v2.tauri.app/learn/window-customization/)).
- The capability needs `core:window:allow-close`, `allow-minimize`, `allow-toggle-maximize`, and `allow-start-dragging` (same page).
- `data-tauri-drag-region` works only on the element that carries it, not its children. Tauri's drag script maximizes on a double-click and otherwise starts a drag ([drag.js](https://docs.rs/crate/tauri/2.11.0/source/src/window/scripts/drag.js)).
- `setDecorations()` changes it at runtime, but on Wayland a window cannot switch to or from the compositor's frame once open ([tao 0.36](https://v2.tauri.app/release/tao/v0.36.0/)). So the window is made with the setting it needs, and changing it takes a restart.

## Linux

- **Fixed for KDE Wayland.** `decorations: false` was ignored on KDE Wayland until tao 0.36 ([tao#899](https://github.com/tauri-apps/tao/issues/899)). The app has tao 0.37.3.
- **Resize.** tao gives an undecorated, resizable window a 5px resize edge of its own ([tao source](https://docs.rs/crate/tao/latest/source/src/platform_impl/linux/event_loop.rs)).
- **No shadow.** `shadow` is unsupported on Linux ([config](https://v2.tauri.app/reference/config/)). KWin's shadow for frameless windows needs a window rule ([KDE](https://planet.kde.org/vlad-zahorodnii-2026-07-16-server-side-drop-shadows/)). A 1px border keeps the window's edge.
- **No window menu.** tao does not open it on a right-click or Alt+Space. GDK's `show_window_menu` does, so we wire it ([GDK](https://docs.gtk.org/gdk3/method.Window.show_window_menu.html)).
- **The system's frame.** KWin draws it by default on Wayland; GNOME's Mutter has GTK draw a header bar ([GNOME](https://wiki.gnome.org/Design(2f)Whiteboards(2f)LegacyWindowDecorations.html)). An app cannot colour either: KWin takes it from the colour scheme, and GTK offers only light or dark ([KDE bug 370610](https://bugs.kde.org/show_bug.cgi?id=370610)).
- **Keep it opaque.** Rounded window corners need a transparent window, and on NVIDIA a WebKitGTK render fault then shows nothing at all ([Tauri](https://v2.tauri.app/develop/debug/linux-graphics/)). Square window corners avoid that.
- Window manager shortcuts, such as Meta and drag, still work without a frame ([KDE forum](https://discuss.kde.org/t/borderless-gtk-windows-in-kde-wayland/44612)).

## Windows and macOS

- **Windows.** An undecorated window with a shadow keeps native resize handles (tao 0.32). Snap Layouts on the maximize button need it to answer `HTMAXBUTTON`, which a plugin such as [tauri-plugin-frame](https://github.com/clarifei/tauri-plugin-frame) adds. Windows 11 can colour the system's caption ([DWM](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute)).
- **macOS.** `titleBarStyle: Overlay` with `hiddenTitle` keeps the native traffic lights over our bar ([config](https://v2.tauri.app/reference/config/)).

## What a drawn bar must keep

- The buttons are real buttons with labels ([APG](https://www.w3.org/WAI/ARIA/apg/patterns/button/)), and a right-click on the drag area opens the system's window menu ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/develop/title-bar)).

## What others do

- **VS Code** draws its own on Linux since 1.98, with `window.titleBarStyle: native` to go back ([1.98](https://code.visualstudio.com/updates/v1_98)).
- **Obsidian** offers its own, native, or hidden frame; native is the way out of window manager problems ([forum](https://forum.obsidian.md/t/chrome-border-shows-up-on-obsidian-desktop-1-13-4-on-linux-after-upgrade/116689)).
- **Steam** always draws its own. **GNOME apps** draw header bars ([HIG](https://developer.gnome.org/hig/patterns/containers/header-bars.html)).
