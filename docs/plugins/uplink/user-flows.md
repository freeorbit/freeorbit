# Uplink user flows

Flows for the phases in [overview.md](overview.md). Story IDs point at [user-stories.md](user-stories.md). The main path has AI off. Pause and resume are the app flows in [the app user flows](../../app/user-flows.md) and can happen on any step below. So can step help (APP-23): every step opens with its help unless the user hid it there.

## Journey

```mermaid
flowchart LR
  assess[Assess Gmail] --> choose[Choose provider]
  choose --> setup[Set up new account]
  setup --> move[Move mail contacts calendar]
  move --> forward[Forwarding and filters]
  forward --> discover[Discover and categorize accounts]
  discover --> update[Guided account updates]
  update --> notify[Notify contacts]
  notify --> monitor[Monitor stragglers]
  monitor --> retire[Retire Gmail]
```

## Assess

Covers GM-01 and GM-02.

```mermaid
flowchart TD
  start[Open plugin] --> bring[Bring in a Takeout archive]
  bring --> ok{Read?}
  ok -->|no| retry[Retry or leave]
  ok -->|yes| summary[Show size, contacts, calendars, service estimate]
  summary --> go{Continue?}
  go -->|no| forget[Forget the archive]
  go -->|yes| choose[Choose a provider]
```

The summary says the archive is a snapshot. Mail that arrives after the export is not in it.

## Choose a provider

Covers GM-03 and GM-04. GM-05 is the optional side path when AI is already on. A provider added to the snapshot later is another row on the same list.

```mermaid
flowchart TD
  list[Show each provider's offerings] --> aiOn{AI already on?}
  aiOn -->|no| pick[User picks a provider]
  aiOn -->|yes| ask{User asks?}
  ask -->|no| pick
  ask -->|yes| answer[Answer in the panel. The list stays]
  answer --> pick
  pick --> setup[Set up the new account]
```

## Set up the new account

Covers GM-06. GM-24 feeds the address when it is on a domain the user controls.

```mermaid
flowchart TD
  guide[Show provider-specific signup steps] --> waiting[User creates the account outside the app]
  waiting --> address[User enters the new address]
  address --> check{Address accepted?}
  check -->|no| address
  check -->|yes| move[Move mail, contacts, and calendar]
```

## Move mail, contacts, and calendar

Covers GM-07, GM-08, GM-09, and GM-10. The mail file is the Takeout archive from GM-01.

```mermaid
flowchart TD
  chooseFolders[Choose folders, contacts, calendars] --> copy[Copy with progress]
  copy --> item{Item failed?}
  item -->|yes| retry[Retry that item or acknowledge]
  item -->|no| counts[Compare counts]
  retry --> counts
  counts --> mismatch{Counts differ?}
  mismatch -->|yes| again[Retry or acknowledge and continue]
  mismatch -->|no| forward[Forwarding and filters]
  again --> forward
```

## Forwarding and filters

Covers GM-11 and GM-12.

```mermaid
flowchart TD
  add[Add forwarding address] --> confirm[User confirms Google's mail on the new address]
  confirm --> copyChoice[Keep a copy in Gmail, or not]
  copyChoice --> filters[List filters and labels]
  filters --> mark[Mark recreate or ignore]
  mark --> discover[Discover services]
```

## Discover and categorize

Covers GM-13, GM-14, GM-15, GM-32, and GM-43. The scan reads headers only and makes one row per organization: a known kind of subject, list headers, mail the user sent to a non-personal domain, or the same organization more than once. The scan list shows the count, the years, the kinds, and the category. It does not show domains, addresses, subjects, or bodies. A catalog hit on a domain or a service address names the service, attaches the guide, and sets the category. On a miss, the first kind that maps suggests Finance, Subscriptions, Shopping, or Newsletters, and a government domain ending suggests Government. Otherwise the row stays Unsorted. Social, Work, and Health come from the catalog, the user, or the assistant's marked suggestion (GM-42). Within a category, rows go by an importance score whose reasons the row shows. Two rows of one organization under different domain endings are one row, which the user can split. A move by the user wins, including over a later plugin update. A service added by name starts Unsorted and says there is no mail behind it. The scan tab explains the scan, says deleted mail cannot be found, and points at adding a service by name. The checklist tab explains that the groups and the suggested order are the user's to change. Each explanation is a help strip under the tabs, on screen with AI off, and neither is the assistant. Hidden stays hidden until the user brings it back.

```mermaid
flowchart TD
  scan[Scan headers for organizations] --> scanHelp[Step explains the scan]
  scanHelp --> catalog{Catalog hit on domain or address?}
  catalog -->|yes| named[Name the service, attach the guide, set the category]
  catalog -->|no| kinds{One clear kind?}
  kinds -->|yes| suggested[Suggest Finance, Shopping, Subscriptions, or Newsletters]
  kinds -->|no| unsorted[Leave Unsorted]
  named --> listHelp[Step explains groups and order]
  suggested --> listHelp
  unsorted --> listHelp
  listHelp --> fix[User can move a service]
  fix --> add[User can add a service by name]
  add --> order[Show suggested order]
  order --> reorder[User can reorder]
  reorder --> updates[Guided updates]
```

## Guided account updates

Covers GM-16, GM-17, GM-18, GM-31, GM-33, and GM-34. The checklist tab explains itself in a help strip the user can hide. The list shows the name, the category, the status, and the suggested task. The open service shows the guide as four task tabs, Change email, Other emails, Unsubscribe, and Delete account, opening on the suggested one. Everything below happens on the tab on screen, and each tab's guide is its own. The user can add a task of their own as a tab after ours, then rename or remove it. The open service shows the scan facts and the domains and service addresses seen in this archive, and no subjects or bodies. It shows the user's own guide where they wrote one, otherwise our sections (APP-24), otherwise the gap. Their guide is sections or one pasted note. Paste replaces the sections, and sections replace the note. Clear removes whichever they wrote. Their guide stays on this machine and is not sent. "Use our guide" returns to the shipped sections and removes theirs. A plugin update brings a newer guide and keeps theirs, with a note. The user repeats the loop until they choose to move on. Remaining "to do" rows are allowed.

```mermaid
flowchart TD
  list[Show checklist, help strip, and progress] --> row[Open one service]
  row --> seen[Show scan facts and addresses seen in the archive]
  seen --> tab[Open the suggested task's tab, or the one the user picks]
  tab --> own{User wrote their own for this tab?}
  own -->|yes| mine[Show my sections or my pasted note]
  own -->|no| hasGuide{Our guide exists?}
  hasGuide -->|yes| read[Show our sections]
  hasGuide -->|no| gap[Say we have no guide yet, or that our sources do not cover this task]
  mine --> revert{Use our guide?}
  revert -->|yes| read
  revert -->|no| status
  read --> edit{Edit?}
  gap --> edit
  edit -->|sections| saved[My sections stay on this machine]
  edit -->|paste| pasted[Pasted note replaces the sections]
  edit -->|no| status[Mark done, skipped, delete, or unsubscribe]
  pasted --> saved
  saved --> status
  status --> more{Another service?}
  more -->|yes| list
  more -->|no| notify[Notify contacts]
```

## Notify contacts

Covers GM-19 and GM-20. GM-30 can replace the template body only when AI is on and the user asks.

```mermaid
flowchart TD
  people[Select contacts, or none] --> none{Any selected?}
  none -->|no| monitor[Monitor stragglers]
  none -->|yes| template[Edit the template]
  template --> confirm[Confirm recipient count]
  confirm --> send[Send from the new address]
  send --> failed{Any failures?}
  failed -->|yes| retrySend[Retry failed recipients]
  failed -->|no| monitor
  retrySend --> monitor
```

## Monitor stragglers

Covers GM-21.

```mermaid
flowchart TD
  watch[Watch the new mailbox for mail the snapshot missed] --> proposal{New service proposed?}
  proposal -->|no| stay[Keep watching or move on]
  proposal -->|yes| decide{Accept?}
  decide -->|accept| checklist[Add a checklist row]
  decide -->|dismiss| watch
  checklist --> watch
  stay --> retireChoice[Retire, or come back later]
```

## Retire Gmail

Covers GM-22 and GM-23.

```mermaid
flowchart TD
  takeout[Walk through Takeout] --> backed{Backup done or explicitly skipped?}
  backed --> choice{Dormant or delete?}
  choice -->|dormant| finish[Mark the journey finished]
  choice -->|delete| warn[Warn about the rest of the Google account]
  warn --> sure{Confirm delete?}
  sure -->|no| finish
  sure -->|yes| deleted[Mailbox delete requested]
  deleted --> finish
```

## Advanced options

These join the phases above. They are always shown. Own domain and IMAP carry an Advanced tag, and export does not. Covers GM-24, GM-26, and GM-27. GM-25 was removed and merged into GM-01.

```mermaid
flowchart TD
  adv[Advanced options] --> domain[Enter an own-domain address at setup]
  adv --> imap[Connect with IMAP and an app password]
  adv --> export[Export the checklist at any time]
  domain --> mainPath[Same phases as the default journey]
  imap --> mainPath
```

## Optional assistant

Only when AI is on. Covers GM-05, GM-28, GM-29, GM-30, and GM-42. Comparing providers and asking why a sender was flagged leave the list, the pick, and the category as they were. Asking for a guide (GM-29) returns a structured proposal in the panel. The prompt is the service name and its domains, not mail, subjects, bodies, or addresses. The proposal replaces nothing until the user saves it as their guide. If they already wrote one, Save asks, then replaces it. The shipped guide stays, and "Use our guide" still returns to it. Closing the panel or turning AI off returns to the phase the user was already in.

Suggest categories (GM-42) sends each unplaced service's name and domains to Claude, after a confirmation with the estimate. Each answer is marked as the assistant's on its row until the user confirms it or moves the service, and never changes a category the user set.

```mermaid
flowchart TD
  phase[User is on a phase that already works] --> ask{User asks the assistant?}
  ask -->|no| phase
  ask -->|compare providers| answer[Answer in the panel. The list and the pick stay]
  ask -->|why flagged| reason[Explanation beside the row. The category stays]
  ask -->|find or check a guide| proposal[Structured proposal in the panel]
  ask -->|draft note| draft[Draft the user can keep or discard]
  ask -->|suggest categories| send{Confirm what is sent and the estimate?}
  send -->|no| phase
  send -->|yes| marked[Unplaced rows get a marked suggestion. My moves stay]
  marked --> phase
  proposal --> save{Save as my guide?}
  save -->|no| phase
  save -->|yes| already{I already wrote one?}
  already -->|yes| confirm[Ask, then replace mine]
  already -->|no| stored[Stored as my guide. Shipped guide unchanged]
  confirm --> stored
  stored --> phase
  answer --> phase
  reason --> phase
  draft --> phase
```

## Find guides in bulk

Only when AI is on and Claude is connected (APP-44). Covers GM-35 to GM-41, added 2026-11-13. The three cases are one tab: a first import lands on Find new, guides that may be stale are in Check existing, and new guides wait in Review while they already show on their service. What is sent for each service is its name, its domains, and the task names. The run stops at the cap, and nothing retries on its own.

```mermaid
flowchart TD
  open[Open Accounts, Guides tab] --> claude{Claude connected?}
  claude -->|no| settings[Say so, link to Settings]
  claude -->|yes| view{Which view?}
  view -->|Find new| find[Services with no guide, in suggested order]
  view -->|Check existing| stale[Guides older than 12 months, or flagged]
  view -->|Review| review[Found guides not checked yet]
  find --> pick[Top services ticked up to the cap. User changes ticks]
  stale --> pick
  pick --> confirm[Confirm: what is sent, Claude picks pages, estimate, cap]
  confirm -->|cancel| view
  confirm -->|fetch| run[Run: each service searched, read, written, checked]
  run --> cap{Next service would pass the cap, or Stop?}
  cap -->|yes| summary
  cap -->|no| run
  run --> summary[Summary: found, left out with reasons, spent]
  summary --> placed[Each found guide shows on its service, not checked yet]
  placed --> review
  review --> bulk{Tick guides}
  bulk -->|Mark checked| checked[Mark changes to checked]
  bulk -->|Discard| gone[Asks, then removes]
  bulk -->|Edit| editor[Editor one after another, Save makes it my own guide]
  checked --> dev{Developer build?}
  dev -->|yes| ship[Add to shipped catalog: file preview, written to the repo copy]
  dev -->|no| done[Back to the checklist]
  ship --> done
```

On a service, the guide tab shows Mine, Ours, or Found, in that order of precedence, with a switch between those that exist (GM-38). A check whose steps still match keeps the guide and changes only its date and sources (GM-39).

```mermaid
flowchart TD
  tab[Open a service's task tab] --> mine{My own guide?}
  mine -->|yes| showMine[Show mine. Switch offers Ours and Found where they exist]
  mine -->|no| found{Found guide newer than ours?}
  found -->|yes| showFound[Show Found, not checked yet. Switch to Ours]
  found -->|no| ours{Our guide?}
  ours -->|yes| showOurs[Show ours. Switch to Found if one exists]
  ours -->|no| gap[No guide yet. Find guides, Find a guide, or Write a guide]
  showFound --> act{Mark checked, Edit, or Discard}
  act --> tab
