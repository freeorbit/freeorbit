# Motion: research

Research for the Freeorbit look's motion, 2026-11-29 (CH-57): what the major design systems, accessibility rules, and Tauri's webviews say about animation in a calm desktop app. The motion the app has today is in [states.md](../design/states.md#motion).

## What the design systems say

They agree: desktop motion is short, mostly 100 to 300ms. Entering eases out and leaving eases in. Something moves only when the movement explains something. A very frequent action gets little or no motion.

| System | Durations | Easing | Warns against |
| --- | --- | --- | --- |
| [GNOME, libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1.3/class.Animation.html) | 200ms on buttons, focus, and the backdrop ([stylesheet](https://raw.githubusercontent.com/GNOME/libadwaita/main/src/stylesheet/_common.scss)) | ease-out-quad, `cubic-bezier(.25,.46,.45,.94)`, and springs | Flashing; every animation is skipped when animations are off |
| [KDE, Kirigami](https://codebrowser.dev/kde/kirigami/src/platform/units.h.html) | 50, 100, 200, 400ms ([MR 205](https://invent.kde.org/frameworks/kirigami/-/merge_requests/205)) | None set | Durations follow the user's animation speed |
| [Apple](https://developer.apple.com/design/human-interface-guidelines/motion) | None given | None given | Motion on frequent actions, motion as the only signal, making people wait |
| [Material 3](https://github.com/material-components/material-components-android/blob/master/docs/theming/Motion.md) | 50 to 1000ms, longer for larger areas; about 150 to 200ms on desktop ([M1](https://m1.material.io/motion/duration-easing.html)) | Standard `(.2,0,0,1)`, accelerate `(.3,0,1,1)` | Past 400ms feels slow |
| [Fluent 2](https://fluent2.microsoft.design/motion) | 50 to 500ms ([durations](https://raw.githubusercontent.com/microsoft/fluentui/master/packages/tokens/src/global/durations.ts)) | Decelerate `(0,0,0,1)`, easy-ease `(.33,0,.67,1)` ([curves](https://raw.githubusercontent.com/microsoft/fluentui/master/packages/tokens/src/global/curves.ts)) | Sudden motion; a page change is a quick fade, not a slide |

[NN/g](https://www.nngroup.com/articles/animation-duration/) gives 100ms for simple feedback, 200 to 300ms for a dialog, and 400ms at most, with entering a little longer than leaving.

## Accessibility

- **[WCAG 2.3.3](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html).** Motion an action starts can be turned off. Colour and opacity changes that keep size, shape, and place are not motion.
- **[WCAG 2.2.2](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html).** Motion that starts by itself, lasts over 5 seconds, and runs beside usable content can be paused. A spinner beside a working screen is not exempt.
- **[Vestibular triggers](https://webkit.org/blog/7551/responsive-design-for-motion/).** Scaling and zooming, spinning, parallax, 3D shifts, and sideways motion at the edge of view.
- **[Reduced motion](https://web.dev/articles/prefers-reduced-motion).** Keep short crossfades, colour changes, and progress; drop slides, rises, scaling, staggers, shimmer, and count-ups.
- **On Linux.** WebKitGTK maps GNOME's Reduce animation to `prefers-reduced-motion` ([bug 255097](https://bugs.webkit.org/show_bug.cgi?id=255097)), but GTK3 on Wayland may not pass it on ([gtk#5813](https://gitlab.gnome.org/GNOME/gtk/-/issues/5813)), and Tauri 2 uses the GTK3 build. An in-app switch covers that gap.

## The webviews

- **Cheap to animate.** `transform` and `opacity` stay on the compositor in both ([web.dev](https://web.dev/articles/animations-guide)). Shadows, blur on large areas, and layout properties do not.
- **WebKitGTK.** Skia replaced Cairo in [2.46](https://webkitgtk.org/2024/10/04/webkitgtk-2.46.html), which cut the CPU a plain transform animation took ([bug 276580](https://bugs.webkit.org/show_bug.cgi?id=276580)). Damage tracking is on from [2.50](https://webkitgtk.org/2025/11/26/webkitgtk-2.50.html).
- **No GPU.** Tauri's NVIDIA workarounds turn off the fast path or compositing ([Tauri](https://v2.tauri.app/develop/debug/linux-graphics/)), so every animation must still look right at a low frame rate.
- **Newer CSS.** WebView2 has View Transitions, `linear()`, `transition-behavior: allow-discrete`, and `@starting-style`. WebKitGTK has View Transitions from 2.46; the other three are likely from 2.44 to 2.46 but unconfirmed, so each needs `@supports` and a still fallback.

## Patterns for a calm journey

| Pattern | Duration and easing | Risk of gimmick |
| --- | --- | --- |
| Page change | Crossfade 150 to 200ms, ease-out, no slide | Low |
| Tab change | Content crossfades 150ms; the indicator slides 200ms | Low |
| List item added or removed | Fade and rise 4px, 200ms; removed fades 150ms, then the gap closes 200ms | Low |
| A checklist tick | The check draws and fills, 150 to 200ms; no bounce | Low if small |
| A milestone done | One accent glow, about 400ms, with words | Medium: keep it rare |
| Progress | `scaleX`, 300 to 400ms, ease-out | Low |
| A toast | Rise 8px and fade, 200ms in, 150ms out | Low |
| Expand and collapse | 200 to 250ms, small areas only | Low |
| Loading | Keep the 300ms wait, then a slow opacity pulse, not a shimmer | Shimmer: medium |
| Count-ups | Avoid on working figures | High |
| Hover | Colour only, 100 to 150ms | Low |

Restrained examples: GNOME apps; Raycast, whose command menu has no open animation, and Linear, as [Emil Kowalski](https://emilkowal.ski/ui/you-dont-need-animations) describes them; and [Things 3](https://www.macstories.net/reviews/things-3-beauty-and-delight-in-a-task-manager/), with a small animation on each completed task.

## A suggested scale

| Token | Value | For |
| --- | --- | --- |
| fast | 100ms | Press and tick feedback |
| quick | 150ms | State changes, leaving, crossfades |
| base | 200ms | Dialogs, menus, toasts, list items |
| gentle | 300ms | Expand and collapse, progress |
| slow | 400ms | The most, for milestones only |
| ease-out | `cubic-bezier(.2,0,0,1)` | Entering and state changes |
| ease-in | `cubic-bezier(.3,0,1,1)` | Leaving |
| ease-in-out | `cubic-bezier(.33,0,.67,1)` | Something moving on screen |

Linear easing is for a spinner and an indeterminate bar only. Never: bounce, overshoot, confetti, parallax, scaling pages, animating a keyboard action, or past 400ms.
