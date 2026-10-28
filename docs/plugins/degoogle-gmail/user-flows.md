# De-Google Gmail user flows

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

Covers GM-06. GM-24 feeds the address when advanced mode is on.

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

Covers GM-13, GM-14, GM-15, and GM-32. The scan reads headers only and makes one row per organization: a known kind of subject, list headers, mail the user sent to a non-personal domain, or the same organization more than once. The scan tab explains that, says deleted mail cannot be found, and points at adding a service by name. The checklist tab explains that the groups and the suggested order are the user's to change. Each explanation is a help strip under the tabs, on screen with AI off, and neither is the assistant. Hidden stays hidden until the user brings it back.

```mermaid
flowchart TD
  scan[Scan headers for organizations] --> scanHelp[Step explains the scan]
  scanHelp --> groups[Place each service in a category]
  groups --> listHelp[Step explains groups and order]
  listHelp --> fix[User can move a service]
  fix --> add[User can add a service by name]
  add --> order[Show suggested order]
  order --> reorder[User can reorder]
  reorder --> updates[Guided updates]
```

## Guided account updates

Covers GM-16, GM-17, GM-18, and GM-31. The checklist tab explains itself in a help strip the user can hide. The open service shows the user's own guide where they wrote one, otherwise our guide, otherwise the gap. The user's guide stays on this machine and is not sent. "Use our guide" removes it. A plugin update brings a newer guide and keeps the user's own, with a note. The user repeats the loop until they choose to move on. Remaining "to do" rows are allowed.

```mermaid
flowchart TD
  list[Show checklist, help strip, and progress] --> row[Open one service]
  row --> own{User wrote their own?}
  own -->|yes| mine[Show my link and steps]
  own -->|no| hasGuide{Our guide exists?}
  hasGuide -->|yes| read[Show our link and steps]
  hasGuide -->|no| gap[Row says we have no guide yet]
  mine --> revert{Use our guide?}
  revert -->|yes| hasGuide
  revert -->|no| status
  read --> edit{Edit?}
  gap --> edit
  edit -->|yes| saved[My version stays on this machine]
  edit -->|no| status[Mark done, skipped, delete, or unsubscribe]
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

## Advanced mode doors

These join the phases above. They are hidden while advanced mode is off. Covers GM-24, GM-26, and GM-27. GM-25 was removed and merged into GM-01.

```mermaid
flowchart TD
  adv[Advanced mode on] --> domain[Enter an own-domain address at setup]
  adv --> imap[Connect with IMAP and an app password]
  adv --> export[Export the checklist at any time]
  domain --> mainPath[Same phases as the default journey]
  imap --> mainPath
```

## Optional assistant

Only when AI is on. Covers GM-05, GM-28, GM-29, and GM-30. The answer sits next to the step explanation or the service guide and does not replace either. Closing the panel or turning AI off returns to the phase the user was already in.

```mermaid
flowchart TD
  phase[User is on a phase that already works] --> ask{User asks the assistant?}
  ask -->|no| phase
  ask -->|compare providers| answer[Answer in the panel. The list and the pick stay]
  ask -->|why flagged| reason[Explanation beside the row]
  ask -->|how to update| how[Explanation beside the instructions]
  ask -->|draft note| draft[Draft the user can keep or discard]
  answer --> phase
  reason --> phase
  how --> phase
  draft --> phase
```
