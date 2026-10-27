# App user flows

Flows for the shell. Story IDs point at [user-stories.md](user-stories.md). The main path leaves AI off.

## First run

Covers APP-01 and APP-02.

```mermaid
flowchart TD
  launch[Launch app] --> first{First launch?}
  first -->|yes| promise[Show privacy promise]
  first -->|no| resume{Journey in progress?}
  promise --> catalog[Open plugin catalog]
  resume -->|yes| offer[Offer to resume]
  resume -->|no| catalog
  offer -->|resume| workspace[Open plugin workspace]
  offer -->|not now| catalog
```

No model prompt appears on this path.

## Install a plugin

Covers APP-03, APP-04, and APP-09.

```mermaid
flowchart TD
  browse[Browse catalog] --> pick[Select a plugin]
  pick --> perms[Show permission lines]
  perms --> decide{Accept required lines?}
  decide -->|no| stay[Stay in catalog]
  decide -->|yes| install[Install plugin]
  install --> aiLine{Optional AI tools declined?}
  aiLine -->|yes| installed[Plugin installed, AI unused]
  aiLine -->|"accepted, AI still off"| installed
  installed --> start[Start journey]
```

Declining optional AI tools still installs. The AI setting for the app stays off until the user opens settings.

## Turn AI on later

Covers APP-12, APP-13, APP-14, APP-15, and APP-17. This flow is optional. Skipping it is the normal case.

```mermaid
flowchart TD
  settings[Open settings] --> toggle[Turn AI on]
  toggle --> where{Local or cloud?}
  where -->|local, the default| size[Show model size]
  size --> download{Download recommended model?}
  download -->|yes| progress[Show download progress]
  download -->|cancel| stillWorks[Plugin keeps working, AI stays off]
  progress --> panel[Assistant panel available]
  where -->|"cloud, second confirm"| warn[Warn that prompts leave the machine]
  warn --> panel
  panel --> close[Close panel]
  close --> unchanged[Plugin phase and actions unchanged]
```

## Resume a paused journey

Covers APP-10 and APP-11.

```mermaid
flowchart TD
  working[Journey in progress] --> pause[Pause or quit]
  pause --> saved[Phase, checklist, and committed progress saved]
  saved --> later[Launch again later]
  later --> offer[Offer resume]
  offer --> same[Open same plugin, phase, and item]
```

Resume does not depend on AI being on. If AI was on when the user paused and is off when they return, the journey still opens.
