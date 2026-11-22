# Design system audit: what a screen still has to guess

Analysis on 2026-11-22, at the start of chunk 38y, of the 36 ui-kit pieces, `docs/design/frames/shared/frame.css`, and the design docs. It was read beside Atlas NX's Clarity design system, which a designer made in Figma. The decisions it led to are D-DS-063 to D-DS-065.

The counts come from grepping the styles under `packages/ui-kit/src`, `apps`, and `plugins` at commit 04497136. They are the starting rows of the gap register that 38y adds to the design system.

## What Clarity does that we do not

Its method is the model. Its values are not: they are for a light web app (44 to 56px controls, 16px body text, 10 to 16px corners), and Freeorbit stays KDE Breeze.

| Clarity | Freeorbit on 2026-11-22 |
| --- | --- |
| Every component, variant, and state is drawn on one page | States are five bullets in [design-system.md](../design/design-system.md#states) |
| A class for each state (`is-hover`, `is-pressed`, `is-focus`), so a frame can draw it | A frame cannot show hover, focus, or pressed |
| One set of styles for the frames, the spec page, and the app | `frame.css` is a second copy of each piece (D-DS-031) |
| Each component names its sizes, and each spacing token says what it is for | `--space-1` to `--space-7` have no use written beside them |
| A drift table lists every disagreement and every value outside the system | No gap register |
| Type tokens hold size, line height, weight, and letter spacing together | Size and weight are tokens by job; line height and letter spacing are separate, with no pairing rule |
| A brand page: logo, colour, type, writing, accessibility | No brand doc |

Freeorbit is ahead on looks, themes, density, three token tiers, and measured contrast. Clarity has one theme and two tiers.

## States

| State | What the styles hold |
| --- | --- |
| Pressed | No `:active` rule in the ui-kit, the app, or a plugin. |
| Hover | 24 rules in the ui-kit. None on Field, Select's options, Switch, PageTabs, GuideTabs, or SearchField. |
| Focus | 19 `:focus-visible` rules. The outline offset is 1px in some pieces and 2px in others, and -2px once. |
| Disabled | Button fades to half opacity, where the design system says faint text. Field, Select, Switch, and Choice each draw it their own way. |
| Error | Field has an `invalid` class. Select, DateField, and Choice have none. |
| Loading, empty, failed, paused | Asked for in words. No piece draws them. |
| Motion | Two pieces have a transition, Switch and PaneHandle. The Breeze look says hover, expand, and collapse take 120 to 200ms. |

## Sizes written into pieces

These are control sizes, not layout, and no token holds them.

| Piece | Raw sizes |
| --- | --- |
| Button | Heights of 22, 24, 26, and 28px for its small, square, and inline forms. |
| Switch | 36 by 20px, with a 14px knob that moves 16px. |
| Choice | 14 and 16px boxes and dots. |
| DateField | 24px days, a 240px calendar, a 150px field. |
| Field, Select | A 26px small height; 64 and 160px text areas; a 300px list. |
| Status, PageHeader | 14px marks. |
| StepNumber | 20px. |
| GroupBox, OverviewBlock | A title lifted by 11px to sit in the frame. |

## Component tokens

Twelve pieces have them: Button, Field, Select and its menu, Choice (check, radio, segmented, card), Box (panel, inset, rows), ConfirmDialog, HelpStrip, Progress, StepNumber, and both tab indicators.

A look cannot reach these, which have none: Switch, DateField, SearchField, Pill, Status, GroupBox, ListGroup, SelectableRow, and the shape of a tab.

## The spec and the ui-kit list different pieces

- **In the Pieces table, drawn outside the ui-kit:** Shell sidebar, Status bar, Assistant button, Table, History, Request path, and Settings. They are in app and plugin page styles, which hold about 93 KB of CSS.
- **In the ui-kit, not in the Pieces table:** Switch, DateField, SearchField, Choice, Pill, StepNumber, GuideTabs, PageTabs, Box, InfoList, SectionLabel, and PinnedFoot.
- **Error line** is in the Pieces table twice, with different words.

## The frames' copy

`frame.css` is 42 KB. It has 120 classes, named differently from the ui-kit's (`.btn` for Button's `.button`), no state selector of any kind, and 77 lines with a raw pixel value. The ui-kit's styles are CSS modules, so their class names are hashed and a plain HTML frame cannot use them as they are.

## What follows

| Chunk | What it does |
| --- | --- |
| 38y | Writes the spec with no visual change: a spec per piece, layout recipes, the gap register, and the brand page. |
| 38z | Fills the state gaps in the ui-kit and the frames: pressed, hover, disabled, error, and motion, with their tokens. |
| 39a | Gives the frames and the ui-kit one set of styles (D-DS-064). It needs its Step 3 first. |
| 39b | Generates the gallery of every piece and state for each look, and adds a check that fails a piece with a state missing. |

All four go before chunk 36, so looks and themes build on the spec.

## Sources

- Atlas NX's `docs/design/design-system.md`, `frames/shared/tokens.css`, and `frames/shared/components/`, read 2026-11-22.
- [KDE Human Interface Guidelines](https://develop.kde.org/hig/) and Breeze's own metrics, for the values 38y and 38z write down.
