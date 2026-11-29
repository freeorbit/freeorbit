# Media capture

How the shots and clips in `media/` are made from the real app, for the README, the website, and the video (CH-48, D-APP-116).

## Run it

```bash
pnpm media:capture                   # every entry in media/shots.json
pnpm media:capture catalog           # only the entries named
```

It needs `Xvfb` and `ffmpeg` ([tools.md](../workflow/tools.md)), and the debug build that `wf app` starts ([app-testing.md](app-testing.md#build-and-start)). Each run overwrites its files in `media/`, so commit what changed after looking at it.

## How it works

- **A hidden display.** The app runs on its own Xvfb display, from `:90` up, with X11 and software painting. Nothing opens on the screen, and KDE's Wayland asks no permission to record.
- **The real app.** Each entry starts the app with `wf app` on a test-data scenario as its own instance (`FREEORBIT_AGENT_INSTANCE=8`), so an app you or a screen review run is left alone.
- **With motion.** A test build holds motion still so screens are shot at rest; the capture sets `FREEORBIT_AGENT_MOTION=1`, so bars ease and a running icon turns (D-APP-130).
- **WebKit's DMA-BUF renderer stays on.** Turned off with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, the page never loads on Xvfb ([troubleshooting](../log/troubleshooting.md)).
- **Themes.** It sets the theme through the app's own `set_appearance` command, then reloads, so a shot is what a user who picked that theme sees.
- **A shot** is one frame of the window, as `media/<name>-<theme>.png`, with no cursor.
- **A clip** walks the Reach first, then records the window while its `then` steps run, as `media/<name>-<theme>.mp4`: H.264, no sound, ready to stream. One over 10 MB, the README's limit, is named so its steps can be cut.
- **No still stretch.** A stretch where nothing changes shows its first 1.5 seconds, a pause to read, and plays the rest six times faster, so a clip never looks stuck (D-APP-130).

## The shot list

`media/shots.json` is a list of entries:

| Field | What it holds |
| --- | --- |
| `name` | Lowercase words joined by dashes. The file names start with it. |
| `kind` | `shot` or `clip`. |
| `size` | The window, such as `1200x760`. The smallest the app allows is `800x560`. |
| `reach` | A scenario, then `wf app` run steps, joined by ` › `, as the screen lists write a Reach. Steps start with `go #/...`; a scenario alone shoots the page the app opens on. |
| `themes` | `light`, `dark`, or both. Both when left out. |
| `then` | A clip's steps, recorded. Give each a `wait` long enough to be seen. |

- **Take a Reach from a screen list.** The screen lists (`docs/app/design/screens.md` and each plugin's) already hold a Reach for every screen.
- **Live services need time.** A scenario that starts GreenMail, such as `gmail-overview-running-live`, needs `wait 8000` before the server answers.
- **Synthetic data only.** Every scenario is built from `tools/testdata`, so no shot holds a real person's mail or name.

## The social preview

`media/social-preview.png` is the picture GitHub shows when the repo is linked: 1280 by 640, under 1 MB, uploaded by hand under the repo's Settings, General, Social preview.

ImageMagick draws it from the app icon, the headline (D-APP-117), the trust line, and a frame of `uplink-checklist-dark.mp4`, in Noto Sans. Draw it again when the headline or the checklist screen changes.

## Licence

The shots and clips are under CC-BY-SA-4.0, as the docs are ([COPYING.md](../../COPYING.md)).
