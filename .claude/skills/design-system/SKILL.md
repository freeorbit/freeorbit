---
name: design-system
description: Finds what the design system says before a frame, a ui-kit piece, or a page style is drawn or changed, and says what to do when it says nothing. Use before editing any style, any component in packages/ui-kit, or any design frame, and when a screen needs a size, a gap, a state, or a piece.
---

# Design system

The design system is in `docs/design/`. A frame, a ui-kit piece, and a page style follow it, and nothing in them is guessed (D-DS-065). The gates that hold it are D-DS-066.

## Steps

1. **Find the piece.** `npx wf doc:find <Piece> docs/design/pieces` prints its forms, sizes, parts, tokens, and keys. The files are `controls.md`, `feedback.md`, `content.md`, `layout.md`, and `shell.md`.
2. **Find its states.** `docs/design/states.md` has one row for each piece: hover, focus, selected or on, disabled, and refused. "None" there is a gap, not a choice.
3. **Find the gap or the size.** `docs/design/spacing.md` says which space token goes between what, each box's padding, and the window's fixed sizes.
4. **Find the words.** `docs/design/brand.md` has the word list: one word for each thing.
5. **When the spec says nothing, stop.** Add a row to `docs/design/gaps.md`, with the next number, and ask the designer with a recommendation, as `AGENTS.md` says. The answer goes into the spec first, then the screen uses it.
6. **Change the spec with the piece.** A new form, size, state, or token of a ui-kit piece is added to its section in `docs/design/pieces/` and gets a sample in `apps/desktop/src/gallery` in the same change. Then run `pnpm design:pieces`.
7. **Run the checks.**
   - `pnpm design:looks` fails a raw look value, a raw size in a ui-kit piece, more raw sizes in a page than before, and a token nothing defines.
   - `pnpm design:controls` fails a screen that draws its own control or box.
   - `pnpm design:frames` fails a frame's unknown class or inline look value.
   - `pnpm design:stale` fails a frame with a piece's old markup.
   - `pnpm design:snapshots` fails a piece whose picture changed with no decision.

## Rules that are easy to miss

- **A page places pieces.** It draws no button, field, box, or row of its own, and sets no color, border, corner, or font.
- **A size is a token.** A shared one is in `packages/ui-kit/src/tokens.css`. One piece's own is `var(--piece-part, default)` in that piece's style.
- **An allow list is not a way out.** A new entry in `tools/design/theme-allow.json` or `controls-allow.json` says why, and a raised count or a new box needs a decision.
- **Values come from Breeze**, in `docs/design/looks/breeze.md`. A look changes token values and never a screen's layout.
