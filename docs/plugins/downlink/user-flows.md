# Downlink user flows

Flows for the phases in [overview.md](overview.md). Story IDs point at [user-stories.md](user-stories.md). The main path has AI off. Pause and resume are the app flows in [the app user flows](../../app/user-flows.md) and can happen on any step below. So can step help (APP-23): every step opens with its help unless the user hid it there.

## Journey

The phases run for each company on its own. The overview is where the user starts and comes back to.

```mermaid
flowchart LR
  overview[Overview] --> where[Where you live]
  where --> pick[Pick companies]
  pick --> ask[Choose what to ask]
  ask --> letter[Read the letter]
  letter --> send[Send it yourself]
  send --> wait[Wait for the answer]
  wait --> reply[Record the reply]
  reply --> follow[Remind or complain]
  follow --> close[Close the request]
  close --> later[Check again later]
  later --> ask
```

## Overview

Covers DR-01. The suggested step is the first of these that applies.

```mermaid
flowchart TD
  open[Open Downlink] --> lived{Where you live set?}
  lived -->|no| where[Where you live]
  lived -->|yes| any{Any company?}
  any -->|no| pick[Pick companies]
  any -->|yes| late{Anything late?}
  late -->|yes| oldest[Suggest the most late request]
  late -->|no| due{Anything due in seven days?}
  due -->|yes| soonest[Suggest the earliest due]
  due -->|no| unsent{A request not sent?}
  unsent -->|yes| draft[Suggest finishing it]
  unsent -->|no| more[Suggest picking another company]
```

Every request stays one click away, whatever the suggestion is. Late is worked out from today's date on every open.

## Prepare

Covers DR-02 to DR-05. DR-05 starts in Uplink (GM-33), through the app's hand-over (APP-37).

```mermaid
flowchart TD
  where[Pick where you live] --> covered{EU, EEA, or UK?}
  covered -->|no| hand[Say it is not covered. Record by hand, with a plain letter and no due date]
  covered -->|yes| law[Use that law and regulator]
  law --> source{Where from?}
  source -->|list| search[Search the shipped list]
  source -->|own| add[Add a company and its contact]
  source -->|Uplink| handover[Hand-over from Uplink]
  search --> onList{Already on my list?}
  add --> onList
  onList -->|yes| openIt[Open it]
  onList -->|no| added[Added, not started]
  handover --> match{Matches the shipped list?}
  match -->|yes| added
  match -->|no| needContact[Added, asks for a contact]
  needContact --> add
```

## Hand-over from Uplink

Covers GM-33, APP-37, and DR-05.

```mermaid
flowchart TD
  uplink[Uplink checklist] --> offer[Send to Downlink]
  offer --> review[See each service, name and domains]
  review --> choose[Leave some out]
  choose --> approve{Approve?}
  approve -->|no| nothing[Nothing is passed]
  approve -->|yes| copy[The app passes a copy]
  copy --> receive[Downlink adds the new ones]
```

Neither plugin reads the other's storage. A later hand-over adds only services Downlink does not have.

## Ask

Covers DR-06 to DR-08.

```mermaid
flowchart TD
  company[Open a company] --> what[Choose access, erasure, marketing, correction]
  what --> letter[Letter from the template]
  letter --> details[Fill in my name and account]
  details --> edit{Edit it?}
  edit -->|yes| own[Edit freely. Use the template puts it back]
  edit -->|no| how
  own --> how{How does the company take it?}
  how -->|email| draft[Copy or open a mail draft]
  how -->|form| form[Open the web form]
  how -->|post| post[Copy or save the letter]
  draft --> mark[Mark sent, with the date]
  form --> mark
  post --> mark
  mark --> clock[Deadline starts]
```

The plugin never sends. Marking it sent is the user's word that it went.

## Wait

Covers DR-09 to DR-11.

```mermaid
flowchart TD
  sent[Sent] --> due[Due date by the law's rule]
  due --> event{What happened?}
  event -->|acknowledged| ack[Note it]
  event -->|asked for ID| id[Waiting on my ID. Deadline pauses]
  event -->|more time| ext[Extended to a new date]
  event -->|answer| answer[Tick what came]
  event -->|refused| refused[Note the reason]
  event -->|nothing by the due date| late[Late]
  id --> proof[Proof sent. Deadline runs again when it arrives]
  proof --> due
  ack --> due
  ext --> due
  answer --> full{All of it?}
  full -->|yes| close[Close as done]
  full -->|no| remind[Reminder]
  refused --> complain[Complaint]
  late --> remind
```

## Follow up

Covers DR-12 to DR-15.

```mermaid
flowchart TD
  remind[Reminder letter] --> remindSent[Mark sent]
  remindSent --> answered{Answered in full?}
  answered -->|yes| done[Close as done]
  answered -->|no, after 14 days, or 30 in the UK| complaint[Complaint to the regulator]
  complaint --> complaintSent[Mark sent, note the reference]
  complaintSent --> outcome{Outcome}
  outcome -->|resolved| done
  outcome -->|I stop| gaveUp[Close as given up]
  done --> erasure{Was it an erasure?}
  erasure -->|yes| check[Set a check date, or none]
  erasure -->|no| finish[Closed]
  check --> checkDue[Check due on the overview]
  checkDue --> again[New access request, filled in]
```

A closed request can be reopened. Its history stays until the user removes it (DR-17).

## Records

Covers DR-16 and DR-17. Export writes a file the user chooses. Remove asks first, and deletes only the plugin's copy, not a letter already sent.

## Optional AI

Covers DR-18 to DR-20. Each is a side path on a step that already works with AI off.

```mermaid
flowchart TD
  step[A step with AI off] --> aiOn{AI already on?}
  aiOn -->|no| same[The step as it is]
  aiOn -->|yes| which{Which help?}
  which -->|a reply| reply[Paste it. A reading against DR-10's list]
  which -->|my rights| rights[Answer in the panel, not legal advice]
  which -->|reword| warn[Warning about legal wording]
  warn --> beside[Reworded letter beside mine]
  beside --> use{Use this?}
  use -->|yes| check[Check it still names the request and deadline]
  use -->|no| same
  reply --> same
  rights --> same
  check --> same
```

The user ticks, edits, and marks every status. The assistant changes none of them.
