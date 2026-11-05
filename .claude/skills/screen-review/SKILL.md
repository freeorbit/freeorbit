---
name: screen-review
description: >-
  The one screen check. Every screen in the screens.md files gets two pictures:
  wide beside its design frame, and narrow in the stress look as a whole page.
  It lists only screens whose app pictures or frame changed since the last
  accept, and the reader names each difference from the frame and each fault
  (clipping, wrapping, things out of view). Use while building a screen, at
  chunk end when UI files or frames changed, before the code review, and when
  Ken reports a visual issue or asks whether a screen looks right.
---

# Screen review

This looks at screens against their frames. It does not test flows; for that, use the `app-testing` skill. The app opens on Ken's screen for every picture, so he can watch.

```bash
R=.claude/skills/screen-review/scripts
```

## The screen list

Every row in every `screens.md` is a screen, and each has a **Reach**: the test-data scenario, then `app-testing` run steps, joined by ` › `.

```text
`downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart`
```

- **Frame tables** hold design frames. A Reach opens the closest scenario on the frame's state. "none: <reason>" means no scenario reaches that state yet, and the reason says what would.
- **"Screens with no frame"** holds test states that no frame draws. They are checked for faults and against their last accepted pictures.
- `node $R/screens.mjs --check` runs in `pnpm check`. It fails on a frame row with no Reach, a Reach naming no scenario, or a scenario on no row. A new frame or scenario gets its row in the same change.

## Two pictures a screen

1. **Wide**: 1280x800 in the default look, beside its frame. Name every difference in layout, structure, color, and the app's own wording.
2. **Narrow**: 800x560 in the stress look (light, round corners, compact, large text), the whole page scrolled and joined. Look for anything cut off, squeezed onto extra lines, out of order, or out of view.

**Reading a pair.** The scenario is the closest one, not a copy of the frame's data.

- Names, counts, and text lengths differ. Set those aside.
- The state must match: the step, the open panel, the branch. When it does not, fix the Reach.
- Everything around the data must match the frame.
- When the data itself causes a fault, such as a long name wrapping badly or text past a margin, raise it with Ken and ask how to fix it.

A screen is listed to read when its app pictures **or its frame** changed since the last accept, or it is new. Each is tagged *app changed*, *frame changed*, *both*, or *new*.

- *Frame changed* means the design moved, so the code follows the frame, or the frame change goes to Ken.
- The frames in scope are rendered from their HTML first, so a pair never shows a stale frame.

## While building

As soon as a screen renders, check it on its own, and fix what differs before building the next one:

```bash
node $R/screens.mjs dr-requests-wait
```

## At chunk end

Before the code review, when UI files or frames changed:

1. **Scope.** `node $R/scope.mjs` says which screens the changes since the last accept reach, and about how long. A shared file reaches every screen, and a changed frame reaches its own. No UI file and no frame changed: stop here. A Rust change can still change words on a screen; if this one did, name those screens.
2. **Run.**
   - `node $R/screens.mjs` checks the screens scope found.
   - `--chunk N` checks the chunk's stories.
   - `--all` checks everything.
   - Names check just those screens.
3. **Look.** With more than three screens to read, start with `node $R/screens.mjs --sheets`, then read each sheet. Read every pair in full that a sheet shows anything off on, and every *frame changed* pair. Enlarge a doubtful spot: crop and scale into `.cache/view/`, since the image reader caches by path.

   ```bash
   magick <picture> -crop 700x300+500+400 +repage -scale 300% .cache/view/crop-1.png
   ```

4. **Fix or record.**
   - Fix a difference or fault now, and run those screens again.
   - A difference Ken accepts goes in the frame or in `decisions.md`, never only in the code.
   - To ask Ken about a difference, send him its pair first, labelled, and name where to look, as [asking.md](../../../docs/workflow/asking.md#how-to-ask) says.
   - A fault you do not fix goes in `docs/log/open-questions.md`.
5. **Report.** Tell Ken each screen read, with a line on what you saw, and what you did not read at full size. A scenario keeps no passwords and no model, so states behind a sign-in or a model answer show "none" in the list.
6. **Accept** only once every listed screen was read and its faults fixed: `node $R/screens.mjs --accept`. It accepts only the last run's screens. Accepted hashes stay on this computer, so on a new one every screen is new.

## Do not

- Do not accept a run you have not read.
- Do not run every screen for a change that cannot reach them.
- Do not change a frame to match the code without Ken's yes.
