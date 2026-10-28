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

## Turn off, uninstall, or delete data

Covers APP-06, APP-07, and APP-08.

```mermaid
flowchart TD
  installed[Plugin installed and on] --> off[Turn off]
  off --> hidden[Hidden from the sidebar, data kept]
  hidden --> on[Turn on]
  on --> installed
  installed --> askUninstall[Ask whether to keep data]
  hidden --> askUninstall
  hidden --> askDelete[State what delete removes and what it does not]
  askUninstall -->|keep data| uninstalled[Plugin uninstalled, data kept]
  askUninstall -->|delete data too| gone[Plugin uninstalled, data gone]
  uninstalled --> askDelete
  askDelete --> confirm[Confirm]
  confirm --> cleared[Folder and keychain entries removed]
```

Turning off, uninstalling, and deleting data do not turn the assistant on. Deleting data does not touch Gmail or the new provider.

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

## Choose appearance

Covers APP-22.

```mermaid
flowchart TD
  openSettings[Open settings] --> appearance[Choose Light or Dark]
  appearance --> accent[Choose an accent]
  accent --> applied[Shell and open plugin use that choice]
  applied --> nextLaunch[Choice still in effect next launch]
```

Changing appearance does not turn AI on, and does not change plugin data or a journey. Importing a theme is not this path.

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
