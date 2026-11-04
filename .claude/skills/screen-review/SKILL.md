---
name: screen-review
description: >-
  Looks over the app's screens from screenshots, for small visual faults a test
  does not catch: corners, clipping, wrapping, and things out of view. A script
  suggests the screens from what changed. The skill asks once whether to run the
  default look, the stress look, both, or to defer, with a recommendation and its
  reason, then reads only the pictures that changed. Use at chunk end when UI
  files changed, before the code review, and when Ken reports a small visual
  issue, asks to check how screens look, or is unsure a screen looks right.
---

# Screen review

This looks at screens. It does not test them. To check a flow works, use the `app-testing` skill.

Screen review compares each picture with the last one accepted, so a screen that never matched its frame passes it. The frame check, below, is what compares with the frame.

The scripts are in `.claude/skills/screen-review/scripts/`.

```bash
R=.claude/skills/screen-review/scripts
```

## 1. Scope

```bash
node $R/scope.mjs
```

On a new computer, or after adding scenarios, run `node $R/sweep.mjs --places` first, which takes about 2 minutes and opens no app. The script compares with the last accepted run and prints the files, the screens they can reach, a suggested look, and the time for each.

- **"No UI file changed."** At chunk end, stop there and ask nothing. A Rust change can still change words on a screen. If this change did, name those screens yourself.
- **Anything else.** Go on to step 2.

Read the suggestion before you pass it on. It is a fact-based start, and you may narrow or widen it if you say why. A full sweep is 112 pictures and about 5 minutes, so never suggest it without a shared file to name.

## 2. Ask once

Unless Ken already said what to run, ask with the structured question tool. Say which screens and why, and for a full sweep name the file that makes it full. The options are:

- **Default**: what a new user sees.
- **Stress**: Light, Round corners, Compact, Large text, and narrow together, where many small faults show.
- **Both.**
- **Defer**: run nothing. No note is needed, since the next run lists everything changed since the last accepted one.

Recommend one, and say why.

## 3. Sweep

```bash
node $R/sweep.mjs --pass stress gmail-move-ready gmail-move-paused app-settings
```

Leave out `--pass` for both looks, and the names for every screen. Pictures go to `.cache/sweep/latest/`, and it lists only those that differ from the accepted ones. A scenario that needs a mail server builds with Podman, and it fails with a line saying so when Podman is missing.

## 4. Look

1. With more than 6 pictures, start with contact sheets, which cost much less: `node $R/sweep.mjs --sheets`, then read each path it prints.
2. Enlarge anything that looks off. Small faults do not show on a sheet, or even in a full picture. Crop and scale, and read the copy under `.cache/view/`, since the image reader caches by path:

   ```bash
   magick <picture> -crop 700x300+500+400 +repage -scale 300% .cache/view/crop-1.png
   ```

3. Look for corners that do not follow their box, anything clipped or cut off, text squeezed onto extra lines, empty boxes, the open item out of view, and a change you did not expect.

## 5. Report and accept

- Fix a small fault now, and sweep those screens again.
- A fault you do not fix goes in `docs/log/open-questions.md`. There is no ledger for these.
- Tell Ken each screen that changed, with a line on what you saw. Say what you did not read at full size.
- A scenario holds no passwords, so a screen behind a sign-in shows as signed out. Panel states, such as a question waiting for an answer, are not in any scenario. They need a scripted run with `app-testing`.

Accept only what you looked at, once faults are fixed:

```bash
node $R/sweep.mjs --accept
```

Accepted pictures stay on this computer. On a new computer every picture shows as new, and the first run is a full one.

## Frame check

At chunk end, before the sweep:

```bash
node $R/frames.mjs --chunk 30
```

Each frame whose stories meet the chunk's goes beside the app in the same state, at `.cache/frames/<frame>.png`, with the whole page at 800x560 in `<frame>-narrow.png`. The state comes from the frame's Reach cell in `screens.md`: a scenario, then `app-testing` run steps, joined by ` › `. A frame with no Reach is listed, with the reason.

Read every pair. Name each difference in layout, text, and color, and fix it or ask Ken. In the narrow picture, look for anything cut off, squeezed, or out of order. The app opens on Ken's screen for each frame, so he can watch.

## Do not

- Do not run this in `pnpm check`, or sweep every screen for a change that cannot reach them.
- Do not accept pictures you have not looked at.
