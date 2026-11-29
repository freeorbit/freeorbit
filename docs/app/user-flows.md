# App user flows

Flows for the shell. Story IDs point at [user-stories.md](user-stories.md). The main path leaves AI off.

## First run

Covers APP-01, APP-02, and APP-46.

```mermaid
flowchart TD
  launch[Launch app] --> first{First launch?}
  first -->|yes| promise[Show privacy promise]
  first -->|no| resume{Journey in progress?}
  promise -->|Restore from a backup| restore[Restore, keeping its settings]
  restore --> catalog
  promise -->|Continue| setup[Setup: Look, Comfort, Updates, the assistant]
  setup -->|Finish or Skip setup| catalog[Open plugin catalog]
  resume -->|yes| offer[Offer to resume]
  resume -->|no| catalog
  offer -->|resume| workspace[Open plugin workspace]
  offer -->|not now| catalog
```

No model prompt appears on this path. A launch after quitting during the setup opens the setup at the step left. Run setup again, under General, opens the same steps with the current choices.

## Install a plugin

Covers APP-03, APP-04, and APP-09.

```mermaid
flowchart TD
  browse[Browse catalog] --> pick[Select a plugin]
  pick --> perms[Show permission lines]
  perms --> decide{Accept required lines?}
  decide -->|no| stay[Stay in catalog]
  decide -->|yes| install[Install plugin]
  install --> aiLine{Optional AI actions declined?}
  aiLine -->|yes| installed[Plugin installed, AI unused]
  aiLine -->|"accepted, AI still off"| installed
  installed --> start[Start journey]
```

Declining optional AI actions still installs. The AI setting for the app stays off until the user opens settings.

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

Covers APP-12, APP-13, APP-14, APP-15, APP-17, and APP-44. This flow is optional. Skipping it is the normal case.

```mermaid
flowchart TD
  settings[Open settings] --> toggle[Turn AI on]
  toggle --> where{Local or cloud?}
  where -->|local, the default| found{Ollama answering at the address?}
  found -->|yes| pick[Pick a default model]
  found -->|no| size[Show size, memory, and sources]
  pick --> panel
  size --> download{Download recommended model?}
  download -->|yes| progress[Show download progress]
  download -->|not now, or cancel| stillWorks[Plugin keeps working]
  progress --> check[Start the runner and see it answer]
  check --> panel[Assistant panel available]
  where -->|"cloud, second confirm"| warn[Warn that prompts leave the machine]
  warn --> kind{Claude or another service?}
  kind -->|"OpenAI-compatible"| address[Address, model, and key]
  kind -->|Claude| claudeWarn[Also say Claude's web tools run at Anthropic and pick their pages]
  claudeWarn --> key[Paste the key, kept in the keychain]
  address --> test[One fixed test message]
  key --> test
  test --> panel
  panel --> close[Close panel]
  close --> unchanged[Plugin phase and actions unchanged]
```

## Use a plugin's assistant

Covers APP-29, APP-30, and APP-31. AI is already on.

```mermaid
flowchart TD
  open[Open the panel in a plugin] --> recommended{Plugin's recommended model downloaded?}
  recommended -->|yes, or none named| chat[Ask by typing or a button]
  recommended -->|no| card[Show name, reason, size, and Download]
  card -->|Download| download[Download with progress and cancel]
  card -->|Dismiss| chat
  download --> chat
  chat --> switch{Change model?}
  switch -->|local, downloaded| chat
  switch -->|"cloud, first time"| confirm[Second confirmation]
  confirm --> chat
```

The app may look at another address the user set, on their own network. It then says that what they ask goes there. The panel arrives with chunk 20c.

## Update the app

Covers APP-05 and APP-20. The check is a network call, so it runs only when the user asks or allowed it at launch.

```mermaid
flowchart TD
  check[Check now, or at launch if allowed] --> ready{Newer version?}
  ready -->|no| done[Stay on this version]
  ready -->|yes| install[Install, after saying what pauses]
  install --> verify{Signature matches?}
  verify -->|no| refused[Refused, nothing changes]
  verify -->|yes| restart[Pause jobs, install, restart]
  restart --> lines{Plugin asks for something new?}
  lines -->|no| resume[Offer to resume]
  lines -->|yes| ask[Plugin stays off, data kept, ask]
  ask -->|accept| resume
  ask -->|keep it off| off[Plugin stays off]
```

## Release a version

Covers APP-27, APP-34, APP-35, APP-36, and APP-38. Only the maintainer takes this path. Pre-releases are published on GitHub as pre-releases and never reach the feed. The host step waits on APP-38.

```mermaid
flowchart TD
  bump[Bump the version and write the changelog] --> check[pnpm check passes locally]
  check --> tag[Tag vX.Y.Z or vX.Y.Z-rc.N on main]
  tag --> build[CI builds AppImage and NSIS]
  build --> agree{Tag and versions agree, build passes?}
  agree -->|no| nothing[Nothing is staged]
  agree -->|yes| approve{Maintainer approves signing?}
  approve -->|no| nothing
  approve -->|yes| draft[Signed draft release with feed file]
  draft --> rc{Pre-release?}
  rc -->|yes| prepub[Published on GitHub as a pre-release, installed by hand]
  rc -->|no| review[Maintainer tries the draft]
  review --> publish[Published on GitHub as a release]
  publish --> host{Update host set up?}
  host -->|no| byhand[Installed by hand]
  host -->|yes| feed[Copied to the host, feed last]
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

## Choose a look and theme

Covers APP-39, with APP-22 and APP-26.

```mermaid
flowchart TD
  openSettings[Open Settings, Appearance] --> look[Choose a look]
  look --> theme[Choose one of its themes]
  theme --> mode[Light or Dark picks its version]
  mode --> prefs[My accent, density, text size, and font stay]
  prefs --> applied[Shell and every plugin drawn in it at once]
  applied --> nextLaunch[Still in effect next launch]
  applied --> reset{Reset to defaults?}
  reset -->|yes| breeze[Breeze, its default theme, default preferences]
```

A look changes how pieces are drawn, never what a screen holds. No plugin changes.

## Install a community look or theme

Covers APP-40 to APP-42.

```mermaid
flowchart TD
  browse[Catalog, Looks and themes] --> pick[Open one: picture, author, what it is]
  pick --> install[Install]
  install --> check{Well formed, values allowed, contrast kept?}
  check -->|no| refused[Refused, one sentence why]
  check -->|yes| listed[Listed in Settings, Appearance]
  listed --> use[I choose it there, APP-39]
  listed --> remove[Remove later]
  remove --> back{It was in use?}
  back -->|yes| breeze[Breeze and its default theme]
  back -->|no| gone[Removed, nothing else changes]
```

A look or theme holds values only. It runs no code, reaches no address, and asks for no permissions.

## Back up and restore

Covers APP-21.

```mermaid
flowchart TD
  settings[Settings: Back up now] --> pass[Choose a passphrase twice]
  pass --> save[Pick where to save]
  save --> done[Encrypted file written]
  firstRun[First run, after the privacy promise: Restore from a backup] --> pick[Pick the backup file]
  restore[Settings: Restore] --> pick
  pick --> enter[Enter the passphrase]
  enter --> replace{Data already here?}
  replace -->|"yes, confirm it is replaced"| unpack[Pause jobs, unpack, migrate, restart]
  replace -->|no| unpack
  unpack --> reconnect[Say which accounts to reconnect]
  reconnect --> resume[Offer to resume the journey]
```

A wrong passphrase changes nothing. A backup from a newer version of the app is refused.

## Move the data folder

Covers APP-18.

```mermaid
flowchart TD
  change[Settings: Change] --> pick[Pick an empty folder]
  pick --> confirm[Say what will happen]
  confirm --> pause[Pause running jobs]
  pause --> copy[Copy and check the copy]
  copy -->|check fails| stay[Stay on the old folder, remove the copy]
  copy -->|check passes| restart[Switch to it and restart]
  restart --> remove[Delete the old folder]
  launch[Launch] --> found{Folder there?}
  found -->|yes| open[Open as usual]
  found -->|no| missing[Say it is missing: Try again or Use another folder]
```

## Support Freeorbit

Covers APP-47. Everything here is decided on the device.

```mermaid
flowchart TD
  open[Open the app] --> due{Notice on, not given, 30 days since first run, a job finished, none in the last 365 days?}
  due -->|no| catalog[Sidebar as usual]
  due -->|yes| card[Support card above Settings, or its heart in the folded sidebar]
  card -->|Support Freeorbit or the heart| links[Settings, About, Support: the three links, each opens in the browser]
  card -->|Not now| later[Hidden for a year]
  card -->|I already gave| given[Never shown again]
  about[Settings, About, Support] --> links
  about --> switch[Ask once a year: on or off]
  about --> given
```

## Resume a paused journey

Covers APP-10 and APP-11.

```mermaid
flowchart TD
  working[Journey in progress] --> pause[Pause or quit]
  pause --> saved[Phase and committed progress saved]
  saved --> later[Launch again later]
  later --> offer[Offer resume]
  offer --> same[Open same plugin, phase, and item]
```

Resume does not depend on AI being on. If AI was on when the user paused and is off when they return, the journey still opens.
