# Icons

Every icon the app draws, by the concept it stands for, for anyone drawing a frame or writing a screen. One concept has one icon everywhere ([design-system.md](design-system.md#icons)). This list is the set, locked 2026-11-26 (D-DS-154 to D-DS-158).

## How the set is kept

The list below is the ui-kit's map, in `packages/ui-kit/src/content/Icon/Icon.tsx`, written out with what each icon means.

- **A page names the concept**, such as `<Icon name="move" />`, and never imports Lucide.
- **The frames draw the same glyphs**, from `shared/icons.css`, which `tools/design/icons.mjs` writes.
- **Colors.** A status takes its status color; a row's mark takes the color of what it means, in [the Breeze look](looks/breeze.md#colors-of-the-row-icons). Every other icon takes its text's color.
- **Held by a check.** `node tools/design/icon-set.mjs`, in `pnpm check`, fails a concept or glyph the map and this list disagree on, a glyph two concepts share, a frame drawing a glyph no concept names, and a page importing Lucide (D-DS-160). `icons.css` is built from the map and the kept list, so it cannot drift.
- **Counted 2026-12-14.** 83 concepts, each its own glyph, and 8 kept for later. The Freeorbit look draws 9 of them its own way, [below](#the-freeorbit-looks-own-glyphs).

## The set

### Places and parts

Where you are: the sidebar, page headers, and placeholders.

| Concept | Lucide | Means | Color |
| --- | --- | --- | --- |
| `accounts` | `users` | The Accounts page | its text |
| `activity` | `activity` | The status bar, what is running | its text |
| `assistant` | `sparkles` | The assistant, and what it made | its text |
| `catalog` | `layout-grid` | The plugin catalog | its text |
| `cleanUp` | `eraser` | Clean up, removing what was moved from where it was (D-DS-222) | its text |
| `dataRequests` | `satellite-dish` | Downlink, data requests | its text |
| `finish` | `flag` | Finish, retiring the old mailbox | its text |
| `mail` | `mail` | Mail, and the Uplink plugin | its text |
| `move` | `arrow-right-left` | Moving mail, or sign-ins | its text |
| `passwords` | `key-round` | Passwords and two-factor codes, and the Crosslink plugin (D-PW-014) | its text |
| `prepare` | `clipboard-list` | Prepare | its text |
| `settings` | `settings` | Settings | its text |
| `setup` | `user-plus` | Setting up the new account | its text |
| `strengthen` | `shield-plus` | Strengthen, making sign-ins safer site by site (D-DS-222) | its text |
| `watch` | `eye` | Watching for stragglers | its text |

### Statuses

Always beside their word, in the status color.

| Concept | Lucide | Means | Color |
| --- | --- | --- | --- |
| `done` | `circle-check` | Done | `--color-status-done` |
| `failed` | `circle-alert` | Failed | `--color-status-failed` |
| `none` | `circle-dashed` | Not started | `--color-text-muted` |
| `paused` | `circle-pause` | Paused | `--color-text-muted` |
| `progress` | `circle-dot` | In progress | `--color-status-progress` |
| `running` | `loader-circle` | Running now | `--color-status-progress` |
| `skipped` | `circle-slash` | Skipped | `--color-text-muted` |
| `waiting` | `clock` | Waiting on you | `--color-status-waiting` |

### Actions

On buttons and links, beside their word.

| Concept | Lucide | Means | Color |
| --- | --- | --- | --- |
| `add` | `plus` | Add | its text |
| `collapse` | `panel-left-close` | Collapse the sidebar to its rail, from the status bar (D-DS-182) | its text |
| `clear` | `x` | Clear, close | its text |
| `copy` | `copy` | Copy | its text |
| `delete` | `trash-2` | Delete | its text |
| `download` | `download` | Download | its text |
| `edit` | `pencil` | Edit | its text |
| `expand` | `panel-left-open` | Expand the sidebar from its rail, from the status bar (D-DS-182) | its text |
| `expanded` | `chevron-down` | Open group | its text |
| `export` | `file-down` | Export to a file | its text |
| `external` | `external-link` | Opens outside the app | its text |
| `followUp` | `send` | Send a follow-up | its text |
| `forward` | `forward` | Forward mail | its text |
| `next` | `chevron-right` | Next, open | its text |
| `pause` | `pause` | Pause | its text |
| `play` | `play` | Resume | its text |
| `print` | `printer` | Print | its text |
| `reorder` | `arrow-up-down` | Reorder | its text |
| `retry` | `rotate-cw` | Try again | its text |
| `search` | `search` | Search | its text |
| `update` | `refresh-cw` | Update | its text |

### Things

What a group box, a placeholder, or a step is about.

| Concept | Lucide | Means | Color |
| --- | --- | --- | --- |
| `archive` | `archive` | An archive file, such as a Takeout | its text |
| `backup` | `database-backup` | A backup of the app's data (D-DS-156) | its text |
| `calendar` | `calendar` | Calendars | its text |
| `checkCopy` | `list-checks` | Checking the copy | its text |
| `company` | `building-2` | A company | its text |
| `contacts` | `contact` | Contacts | its text |
| `deadline` | `hourglass` | A deadline | its text |
| `filters` | `filter` | Filters and labels | its text |
| `folder` | `folder` | A folder | its text |
| `history` | `history` | History | its text |
| `info` | `info` | Help and information | its text |
| `law` | `scale` | A law | its text |
| `mailDraft` | `mail-plus` | A draft mail | its text |
| `palette` | `palette` | Looks and themes | its text |
| `privacy` | `shield-check` | Privacy | its text |
| `provider` | `server` | A mail provider | its text |
| `request` | `file-text` | A request letter | its text |
| `residence` | `globe` | Where you live | its text |
| `retire` | `mail-x` | Retiring an address | its text |
| `signIns` | `lock` | Sign-ins saved in the keychain (APP-49) | its text |
| `size` | `gauge` | The size of the job | its text |
| `star` | `star` | A star the user puts on an item, such as a site (D-DS-222) | its text |
| `storage` | `hard-drive` | Storage | its text |
| `support` | `heart` | Supporting Freeorbit (APP-47) | `--color-accent` |
| `suggested` | `lightbulb` | Suggested: a task, a group first, a part next (D-DS-159) | `--color-accent` |
| `tools` | `wrench` | Tools | its text |
### Row marks

Drawn on the importance frames, locked by D-DS-154 and D-DS-155, and colored by D-DS-153. Each stands alone on a list row, with a tooltip and a name read aloud with its row (D-DS-161). In the ui-kit's map since CH-44.

| Concept | Lucide | Means | Color |
| --- | --- | --- | --- |
| `guideOurs` | `book-check` | Our guide | `--color-status-done` |
| `guideYours` | `book-user` | Your own guide | its text |
| `guideFound` | `book-search` | A guide found, not checked | `--color-status-waiting` |
| `guideFlagged` | `book-alert` | A guide flagged as wrong | `--color-status-waiting` |
| `guideNone` | `book-dashed` | No guide yet | `--color-text-muted` |
| `sourceList` | `badge-check` | A category from our list | `--color-status-done` |
| `sourceMail` | `mail-search` | A category from your mail | `--color-text-muted` |
| `assistant` | `sparkles` | A category the assistant suggested | `--color-status-waiting` |
| `sourceYou` | `user` | A category you set | its text |
| `taskChangeEmail` | `mail-pen` | Change email suggested | its text |
| `taskUnsubscribe` | `mail-minus` | Unsubscribe suggested | its text |
| `taskDeleteAccount` | `user-x` | Delete account suggested | `--color-status-failed` |
| `requestCopy` | `file-input` | A request for a copy of my data | its text |
| `requestDelete` | `file-x` | A request to delete my data | its text |

## The Freeorbit look's own glyphs

The Freeorbit look draws nine concepts with glyphs of its own, hand-drawn for its space theme (D-DS-174, D-PW-014). Every other concept, and every concept in Breeze, stays Lucide (D-DS-169). The concept, its Lucide glyph, and what it means stay as above; only the drawing changes.

| Concept | Drawn as |
| --- | --- |
| `mail` | An envelope rising on an orbit |
| `dataRequests` | A dish taking a satellite's signal |
| `catalog` | A constellation of four stars |
| `assistant` | One four-point star, in the star yellow (D-DS-175) |
| `running` | A satellite round its planet; where a busy mark turns, the whole glyph turns |
| `move` | A transfer from one planet to the next |
| `finish` | A ringed planet, arrived |
| `activity` | A satellite parked on its orbit |
| `passwords` | A key with an orbit round its bow (D-PW-015) |

- **The shapes** are in `packages/ui-kit/src/content/Icon/freeorbitGlyphs.ts`, on Lucide's 24px grid, round ends, and the look's stroke, so they sit beside the Lucide icons.
- **The look picks.** `Icon` draws both glyphs, and the look's `--icon-own` and `--icon-standard` show one. Frames get the same shapes from `icons.css`, under the Lucide glyph's name.
- **Colour.** Each takes its text's colour, as every icon does, except the Assistant's star: `--icon-star`, the star yellow, and its button's own colour when the button is on.
- **Another one** needs a decision, as [Adding an icon](#adding-an-icon) says, and a drawing Ken has seen.

## Kept for later

Glyphs `icons.css` holds that no concept names and no frame draws, kept by D-DS-157: `calendar-clock`, `circle-help`, `database`, `id-card`, `landmark`, `lock`, `package`, `power`. A concept that takes one names it here first.

## Adding an icon

The set changes only by a decision, and an agent may propose one (D-DS-158).

1. Look here for a concept that already means it. One concept, one icon.
2. Propose the concept, its Lucide glyph, what it means, and its color, with a picture, to the designer.
3. On a yes, log the decision, add the row here, and add the glyph to the ui-kit's map and to `tools/design/icons.mjs`.
