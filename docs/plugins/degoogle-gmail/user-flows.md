# De-Google Gmail user flows

Flows for the phases in [overview.md](overview.md). Story IDs point at [user-stories.md](user-stories.md). The main path has AI off. Pause and resume are the app flows in [the app user flows](../../app/user-flows.md) and can happen on any step below.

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

Covers GM-13, GM-14, and GM-15.

```mermaid
flowchart TD
  scan[Scan for signup, receipt, newsletter mail] --> groups[Place each service in a category]
  groups --> fix[User can move a service]
  fix --> order[Show suggested order]
  order --> reorder[User can reorder]
  reorder --> updates[Guided updates]
```

## Guided account updates

Covers GM-16, GM-17, and GM-18. The user repeats the loop until they choose to move on. Remaining "to do" rows are allowed.

```mermaid
flowchart TD
  list[Show checklist and progress] --> row[Open one service]
  row --> hasHelp{Link or instructions exist?}
  hasHelp -->|yes| read[Read them and open the link]
  hasHelp -->|no| gap[Row says we have no guide yet]
  read --> status[Mark done, skipped, delete, or unsubscribe]
  gap --> status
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

Only when AI is on. Covers GM-05, GM-28, GM-29, and GM-30. Closing the panel or turning AI off returns to the phase the user was already in.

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
