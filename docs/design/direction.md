# Design direction

How the app and each plugin are laid out. Agreed with Ken on 2026-10-27, starting over from the stories rather than copying one product. It replaces the earlier reference list (Bitwarden for the shell, Obsidian for the catalog, Proton Easy Switch for the journey).

The frames drawn before this date predate it. They get redrawn in the next Step 2 pass. How a redraw is judged stays in [choices.md](choices.md).

## The idea in one paragraph

A plugin is a place, not a tunnel. Opening De-Google Gmail lands on an overview dashboard: every part of the move is a labeled block with its status. The person opens any part in any order and comes back to the overview. One block is marked "Suggested next", so the everyday user always knows where to go, and the rest of the move stays in view.

```mermaid
flowchart LR
  shell[Shell sidebar] --> overview[Plugin overview]
  overview --> partPage[Part page with breadcrumb]
  partPage --> overview
  overview --> accounts[Accounts list-detail]
  accounts --> overview
  shell --> catalog[Catalog]
  shell --> settings[Settings]
```

## Agreed

| Choice | What it means | Why |
| --- | --- | --- |
| Plugin home is an overview dashboard | Each part of the move is a block with a title, its status, and its main action. Any block can be opened. | The move lasts weeks. People leave and come back, and need to see the whole thing at a glance. |
| Suggested next, everything visible | One block carries a "Suggested next" marker. A block that cannot start yet stays visible and says what it needs, with a link to that part. | The everyday user gets one clear next step without hiding the rest. Nothing is greyed out without a reason. |
| Principles before references | These choices come first. One or two products may be used later only to check a drawn frame. | Copying one product brought its sequence with it. |
| Medium density | Several labeled blocks per screen with room around them. Not a compact power-tool table, not a few large consumer tiles. | Calm enough for the everyday user, full enough to show the status of a long move. |
| Frames stay dark | One set of frames, 1280 by 800, one muted accent, danger color only for delete. Light is not a second copy of every frame. | Drawing every screen twice was the reason for one dark set. That still holds. |
| Appearance is a setting | The user can choose Light or Dark, and an accent on top. The shell and every plugin use that choice. The frames stay the dark set. | The user needs to switch appearance, and plugins have to follow without their own colors. |
| Shell sidebar | Left sidebar: installed plugins (De-Google Gmail first), then Catalog, then Settings at the bottom. | Moving between plugins is one click. Settings is always in the same place. |
| Parts open as full pages | An opened part has a breadcrumb (`Gmail / Move mail`), its own status and actions, and a way back to the overview. | A part like moving mail has enough of its own to need the whole content area. The breadcrumb keeps the way back obvious. |
| Accounts as list-detail | Linked services sit in a grouped list on the left (by category or status). The open service shows the scan facts, the domains and addresses seen in the archive, the guide, and the status. | There can be 100 or more services. The person works through them one at a time without losing the list. |
| Long jobs visible from anywhere | Copying mail or scanning shows progress on its block and its page, plus a status bar along the bottom of the window (2026-10-30, was a box in the sidebar). | A job that runs for an hour should not need a screen left open. |
| First-run privacy screen | One full screen on first launch, then the catalog. It can be reopened from Settings. | The promise is read once, on purpose, and is not a banner people dismiss without reading. |
| AI is inline and additive | With AI on, small Explain, Draft, or Ask buttons sit next to the item they help with and open a right-side panel. Ask covers a whole list, such as the providers, and offers suggested prompts. With AI off, the buttons are absent and nothing else changes. | The screen works the same without AI. Help appears where the question comes up. |

Destructive confirmations (delete data, delete the mailbox, uninstall) stay as their own screens, with the consequence written on them.

## Defaults assumed (cheap to change)

These were not asked about. Change them by saying so. They are logged as open items until confirmed.

The overview groups the ten phases of [De-Google Gmail](../plugins/degoogle-gmail/overview.md) into four blocks:

| Block | Phases inside it |
| --- | --- |
| Prepare | Assess, choose provider, set up the new account |
| Move | Mail, contacts, calendar, forwarding, filters |
| Accounts | Discover, guided updates, notify contacts |
| Finish | Monitor stragglers, Takeout backup, retire Gmail |

Top of the overview, above the four blocks: overall progress, the Suggested-next block, and any running jobs.

## Pieces

A screen is built from these. A new piece needs a reason.

- Shell (sidebar with plugins, Catalog, Settings, and an "AI off" or "AI on" note, plus the status bar along the bottom).
- Page header: the path (Dealphabet › De-Google Gmail › Move), title, one short explanation.
- Step help strip (APP-23): a bold "About ..." line, one or two lines of help, and Hide on the right. It sits at the top of the open step's pane, or under the page header where there is no pane. Once hidden, "About this step" brings it back.
- Guide document (APP-24): ordered sections in the open service, in one bordered box with thin lines between sections. A header row has a chevron, a bold title in normal case, and a short summary on the right when collapsed. The whole row toggles. Numbered steps use small round badges. The guide may add one or more link buttons at the bottom of a section, or none. They are quiet buttons with an outbound arrow, and they are hidden when the section is collapsed. Each button's label and address come from the guide. A pasted note uses that same place and has no section buttons. It is separate from the step help strip.
- Why it is on your list: a small block above a service's guide. It shows the message count and years, then the domains and addresses seen in the archive as small chips.
- Overview block: title, status pill, one line of what it holds, main action, "Suggested next" or "Needs ..." note when it applies.
- List row: name, one supporting line, trailing status or quiet action.
- List-detail split: a grouped list on the left, the selected item on the right. Below the breakpoint the list sits above the item (APP-25).
- Part layout: a part page's steps on the left with their status, the open step on the right. Below the breakpoint the steps become a scrolling row above the open step (APP-25).
- Table, for counts and comparisons.
- Button: one accent button for the expected action, quieter buttons for the rest, danger only for delete.
- Refused value: the field gets a stronger border, and a line under it with a small "!" badge says what is wrong and gives an example. It does not use the danger color.
- Status pill: not started, in progress, waiting on you, done, failed, skipped.
- Status bar (the activity indicator): running jobs, with a count, progress, and a link to each job's part. "Nothing running" when idle.

The overview block replaces the generic "card" from the earlier list.

## Frames for the next pass

The App section is drawn (2026-10-27). Its frames are listed in [app screens](../app/design/screens.md). What a plugin will touch is shown on the catalog page before Install, not on a separate permissions screen. The busy Activity indicator is drawn in `app-settings-ai-download`.

The `degoogle-gmail` section is drawn too (2026-10-27). Its frames are listed in [Gmail screens](../plugins/degoogle-gmail/design/screens.md). The overview is drawn in three states: `gm-overview`, `gm-overview-running`, and `gm-overview-waiting`. The AI frames are `gm-prepare-ai` and `gm-accounts-ai`, not an overview AI frame, because the assistant stories (GM-05, GM-28, GM-29) live on those pages.

Part pages share one layout. The steps of the part are listed on the left with their status, and the open step is on the right. Accounts uses tabs instead of a step list, so that its left column can hold the service list.

Advanced-mode doors (own domain, mbox, IMAP, export) show as extra actions on the part page they belong to, not as separate journeys.
