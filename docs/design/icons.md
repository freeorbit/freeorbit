# Icons

Every icon the app draws, by the concept it stands for, for anyone drawing a frame or writing a screen. One concept has one icon everywhere ([design-system.md](design-system.md#icons)). This list is the set, locked 2026-11-26 (D-DS-154 to D-DS-158).

## How the set is kept

The list below is the ui-kit's map, in `packages/ui-kit/src/content/Icon/Icon.tsx`, written out with what each icon means.

- **A page names the concept**, such as `<Icon name="move" />`, and never imports Lucide.
- **The frames draw the same glyphs**, from `shared/icons.css`, which `tools/design/icons.mjs` writes.
- **Colors.** A status takes its status color; a row's mark takes the color of what it means, in [the Breeze look](looks/breeze.md#colors-of-the-row-icons). Every other icon takes its text's color.
- **Measured 2026-11-26.** 62 concepts on 60 Lucide glyphs; no page imports Lucide; every glyph a frame draws is in the map, except the row marks below.

## The set

### Places and parts

Where you are: the sidebar, page headers, and placeholders.

| Concept | Lucide | Means | Color |
| --- | --- | --- | --- |
| `accounts` | `users` | The Accounts page | its text |
| `activity` | `activity` | The status bar, what is running | its text |
| `assistant` | `sparkles` | The assistant, and what it made | its text |
| `catalog` | `layout-grid` | The plugin catalog | its text |
| `dataRequests` | `satellite-dish` | Downlink, data requests | its text |
| `finish` | `flag` | Finish, retiring the old mailbox | its text |
| `mail` | `mail` | Mail, and the Uplink plugin | its text |
| `move` | `arrow-right-left` | Moving mail | its text |
| `prepare` | `clipboard-list` | Prepare | its text |
| `settings` | `settings` | Settings | its text |
| `setup` | `user-plus` | Setting up the new account | its text |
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
| `clear` | `x` | Clear, close | its text |
| `copy` | `copy` | Copy | its text |
| `delete` | `trash-2` | Delete | its text |
| `download` | `download` | Download | its text |
| `edit` | `pencil` | Edit | its text |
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
| `size` | `gauge` | The size of the job | its text |
| `storage` | `hard-drive` | Storage | its text |
| `suggested` | `lightbulb` | Suggested: a task, a group first, a part next (D-DS-159) | `--color-accent` |
| `takeout` | `archive` | A Google Takeout; merges into `archive` (D-DS-156) | its text |
| `tools` | `wrench` | Tools | its text |
### Row marks

Drawn on the importance frames, locked by D-DS-154 and D-DS-155, and colored by D-DS-153. Each stands alone on a list row, with a tooltip and a name read aloud. CH-44 adds them to the ui-kit's map.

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

## Kept for later

Glyphs `icons.css` holds that no concept names and no frame draws, kept by D-DS-157: `calendar-clock`, `circle-help`, `database`, `id-card`, `landmark`, `lock`, `package`, `power`. A concept that takes one names it here first.

## Adding an icon

The set changes only by a decision, and an agent may propose one (D-DS-158).

1. Look here for a concept that already means it. One concept, one icon.
2. Propose the concept, its Lucide glyph, what it means, and its color, with a picture, to the designer.
3. On a yes, log the decision, add the row here, and add the glyph to the ui-kit's map and to `tools/design/icons.mjs`.

## What CH-44 builds

- **The marks in the map.** The row marks and the request kinds join the ui-kit's map; `takeout` merges into `archive`; `backup` draws `database-backup`.
- **A mark with a name.** The ui-kit's `Icon` is hidden from screen readers. A row mark needs a form with a name and a tooltip.
- **The check.** `pnpm check` fails an icon outside the set, a glyph two concepts share, and `icons.css` drifting from the map, and says how to propose one.
