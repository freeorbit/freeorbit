---
name: screen-review
description: >-
  The one screen check. A run is light (screens one change reaches on its
  own), deep (also screens reached through shared code), or deferred, and
  takes the pictures Ken ticks: Default (wide, beside the frame), Narrow (the
  whole page), and the Stress look on top of either. The reader names each difference
  from the frame and each fault (clipping, wrapping, things out of view). Use
  while building a screen, at chunk end after the code review when UI files or
  frames changed, and when Ken reports a visual issue or asks whether a screen
  looks right.
---

# Screen review

This looks at screens against their frames. It does not test flows; for that, use the `app-testing` skill.

A run shoots on one app a core, up to 8, each on its own virtual display (`kwin_wayland --virtual`), off Ken's screen, so he need not wait at it. A whole deep run takes about 2.5 minutes. `--jobs 1` shoots on Ken's screen instead, to watch, and so does a machine without `kwin_wayland`.

- Each screen takes one app session a viewport: the Reach is walked once, the default picture taken, then the stress look put on the same page and taken again.
- Each app builds a scenario once for the run, and copies it for every start.
- A second app keeps its data in its own folder, seen at the first app's path through a private mount, so a picture shows the same path whichever app took it.

```bash
R=.claude/skills/screen-review/scripts
```

## The screen list

Every row in every `screens.md` is a screen, and each has a **Reach**: the test-data scenario, then `app-testing` run steps, joined by ` › `.

```text
`downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart`
```

- **Frame tables** hold design frames. A Reach opens the closest scenario on the frame's state.
- **Unreached frames.** `none, <chunk>: <reason>` means no scenario reaches that state yet, names the open chunk that will, and says what it needs. `cannot: <reason>` is a state run steps cannot hold at all, such as a hover.
- **The count.** `--check` fails a `none` with no chunk or a done one. It, every run, and `pnpm doc:facts status` print how many frames are reached and how many wait on each chunk.
- **The gate.** `node $R/screens.mjs --gate <chunk>` lists each frame showing the chunk's stories that is not reached and does not wait on a later chunk. It runs at chunk start, to ask Ken, and at chunk end, before the code review.
- **"Screens with no frame"** holds test states that no frame draws. They are checked for faults and against their last accepted pictures.
- `node $R/screens.mjs --check` runs in `pnpm check`. It fails on a frame row with no Reach, a Reach naming no scenario, or a scenario on no row. A new frame or scenario gets its row in the same change.

## The pictures

Three boxes, two viewports and a look. Each ticked viewport is shot as a new install shows it; with Stress ticked, it is shot in the stress look too. So up to four pictures a screen.

- **Default**: 1280x800, the viewport, as a new install shows it, beside its frame. Name every difference in layout, structure, color, and the app's own wording.
- **Narrow**: 800x560, the whole page scrolled and joined.
- **Stress look**: light, round corners, compact, large text, for each ticked viewport. Look for anything cut off, squeezed onto extra lines, out of order, or out of view.

**Reading a pair.** The scenario is the closest one, not a copy of the frame's data.

- Names, counts, and text lengths differ. Set those aside.
- The state must match: the step, the open panel, the branch. When it does not, fix the Reach.
- Everything around the data must match the frame.
- When the data itself causes a fault, such as a long name wrapping badly or text past a margin, raise it with Ken and ask how to fix it.

A screen is listed to read when its app pictures **or its frame** changed since the last accept, or it is new. Each is tagged *app changed*, *frame changed*, *both*, or *new*.

- *Frame changed* means the design moved, so the code follows the frame, or the frame change goes to Ken.
- The frames in scope are rendered from their HTML first, so a pair never shows a stale frame.

## Light and deep

`node $R/scope.mjs` gives two lists, and about how long each takes. It follows each screen's page through its imports.

- **Light**: screens a changed file reaches in one place only, such as its own page, its route, or its frame. Quick to check. Counted from the last run, light or deep.
- **Deep**: screens a changed file reaches in more than one place, such as a ui-kit piece two pages use, a file a whole plugin shares, the shell and what it imports directly, the tokens, or the shared frame styles. Counted from the last deep run, with that span's light screens too.
- A screen on both is on the deep list only. A Rust change can still change words on a screen; if one did, name those screens.
- The state lives on this computer in `.cache/screens/state.json`, as the code review keeps its ledger header: the last run, the last deep run, the light runs since, and deferrals.

## While building

As soon as a screen renders, check it on its own, and fix what differs before building the next one. A named run does not move the state:

```bash
node $R/screens.mjs dr-requests-wait
```

## At chunk end

After the code review and the fixes for its findings, when UI files or frames changed. Never start it while the code review runs, because a fix can change a screen, and rebuild the app first so the pictures are of the fixed code:

1. **Scope.** Run `node $R/scope.mjs`. Both lists empty: stop here.
2. **Ask Ken, first question:** light, deep, or defer.
   - Show both lists' counts and times, the light runs waiting, and any deferral.
   - Recommend light. Recommend deep when the light list is empty and the deep one is not, or when two or more light runs are waiting.
   - Defer runs `node $R/screens.mjs --defer` and shoots nothing. Both lists keep growing until a run.
3. **Ask Ken, second question:** which pictures, as checkboxes: Default, Narrow, Stress look.
   - Light starts from Default. Deep starts from all three.
   - Say which are the defaults in the option labels, and that Stress adds to the ticked viewports. Stress with no viewport ticked needs asking again.
4. **Run** `node $R/screens.mjs --light` or `--deep`, with the ticked boxes: `--wide` for Default, `--narrow`, and `--stress`.
   - `--chunk N`, `--all`, and names still check just those screens, without moving the state.
   - `--light` and `--deep` refuse until the code review ledger has reviewed or deferred at HEAD, so the run shoots the code the review left. `--force` is for a run Ken asks for outside chunk end.
5. **Look.** With more than three screens to read, start with `node $R/screens.mjs --sheets`, then read each sheet. Read every pair in full that a sheet shows anything off on, and every *frame changed* pair. Enlarge a doubtful spot: crop and scale into `.cache/view/`, since the image reader caches by path.

   ```bash
   magick <picture> -crop 700x300+500+400 +repage -scale 300% .cache/view/crop-1.png
   ```

6. **Fix or record.**
   - Fix a difference or fault now, and run those screens again.
   - A difference Ken accepts goes in the frame or in `decisions.md`, never only in the code.
   - To ask Ken about a difference, send him its pair first, made with `pnpm design:annotate` with an amber `drift` or red `bug` box on it, and name where to look, as [AGENTS.md](../../../AGENTS.md) says.
   - A fault you do not fix goes in `docs/log/open-questions.md`.
7. **Report.** Tell Ken each screen read, with a line on what you saw, and what you did not read at full size. Give the reached count from the run's last line, and name any frame still waiting on this chunk.
8. **Accept** only once every listed screen was read and its faults fixed: `node $R/screens.mjs --accept`.
   - It accepts only the last run's screens, and only the pictures taken in it.
   - A light run moves the last run and adds its range. A deep run moves both and clears the light runs and any deferral. A run with a screen that did not shoot moves neither.
   - Accepted hashes stay on this computer, so on a new one every screen is new.

Ken can also ask for a review at any time. Ask the same two questions, without defer.

## Do not

- Do not accept a run you have not read.
- Do not run every screen for a change that cannot reach them.
- Do not defer without Ken's answer to the first question.
- Do not change a frame to match the code without Ken's yes.
