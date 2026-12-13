# App user stories

Stories for the shell around plugins. The Gmail journey is in [the plugin stories](../plugins/uplink/user-stories.md).

Acceptance for every story below holds with the AI assistant off and no model downloaded, except the stories in "AI assistant, off by default", which describe the opt-in itself.

## First run

### APP-01. Privacy promise

As an everyday user, I want a short privacy promise on first launch, so that I know a plugin's data stays on this machine.

Acceptance:

- Given I launch the app for the first time, I see what stays local, what is sent only when I choose (something a plugin sends, or a cloud model), and that there is no telemetry by default. Risk: high (privacy)
- I can continue only after the promise is on screen. It is a statement, not a new account to create.
- The step finishes with AI off.
- With every default left, the app makes no network call until I turn on update checks or the catalog fetch. Risk: high (privacy)
- Restore from a backup is offered on the privacy promise screen, after the promise.

### APP-02. First run skips AI

As an everyday user, I want first run to take me to the plugin catalog, so that I am not blocked on choosing a model I do not want.

Acceptance:

- After the privacy promise and the setup (APP-46), the next screen is the catalog.
- First run does not ask me to pick a provider, download a model, or sign in to a cloud AI service.
- The step finishes with AI off.

### APP-46. First-run setup

As an everyday user, I want a short setup after the privacy promise, so that the app looks and behaves my way from the first minute.

Acceptance:

- On a fresh install, after the privacy promise, a setup of a few short steps opens before the catalog. An install updated from an earlier version, or one restored from a backup, does not show it.
- Look: Freeorbit or Breeze, Light or Dark, and the accent, as in APP-22 and APP-39. The app changes as I pick, so I see the choice before I go on.
- Comfort: text size, density, and Reduce motion, as in APP-26, and the title bar, Freeorbit's or my system's (APP-39). A changed title bar applies once the app opens again, and the step says so; finishing the setup offers Restart now.
- Updates: Check when the app opens, off until I turn it on. The step says in plain words what a check sends and to whom, as Settings does. Risk: high (privacy)
- The assistant: a short note that it is off, that everything works without it, and where to turn it on later. It asks nothing, and links to no model download or sign-in (APP-02).
- Each step has Next, and Back from the second on. Back keeps what I picked.
- Every step but the last has Skip setup, which keeps the defaults for the steps not yet seen and opens the catalog. Choices already made are kept. The last step has Finish and Back.
- Each step shows where I am in words above its title, such as "Setup · step 2 of 4".
- Each choice starts on its default, so going through with Next alone leaves the app as a skipped setup does.
- Every choice in the setup is the same setting as in Settings, and changing it later there is the same as changing it here.
- With every default kept, the app makes no network call (APP-01). Risk: high (privacy)
- Quitting during the setup keeps the choices made so far, and the next launch opens the setup where I left it.
- Under General, Run setup again opens the setup from its first step, with my current choices selected. Leaving it part way keeps what I changed.
- Every step can be done by keyboard alone, and each choice is named in words, not by color or picture alone.
- The step finishes with AI off.

## Plugin catalog

### APP-03. Browse plugins

As an everyday user, I want to browse built-in plugins, so that I can see what migrations exist and what each one does.

Acceptance:

- Each entry shows a name, a one-line purpose, and whether it is installed.
- Uplink is present as a built-in plugin.
- The step finishes with AI off.

### APP-04. Review permissions and install

As an everyday user, I want to see what a plugin needs before it installs, so that I can refuse hosts, accounts, or storage I do not want.

Acceptance:

- The prompt lists network hosts, accounts, storage, and optional AI actions as separate lines. Risk: high (privacy)
- Optional AI actions are labeled optional. Installing with those declined still installs the plugin.
- Declining a required line cancels the install. The app tells me which line was required. Risk: high (privacy)
- The step finishes with AI off.

### APP-05. Update a plugin

As an everyday user, I want to update an installed plugin, so that bug fixes reach me without redoing my journey.

Acceptance:

- An update keeps the journey's progress and stored data. Risk: high (irreversible)
- A built-in plugin updates with the app (APP-20). If its new version needs a new permission, the plugin stays off with my data kept, I see the new line, and I can accept it. Refusing keeps the plugin off. Risk: high (privacy)
- The step finishes with AI off.

### APP-06. Disable a plugin

As an everyday user, I want to disable a plugin without deleting it, so that it disappears from the workspace and keeps my data.

Acceptance:

- A disabled plugin is not running and is not the active workspace.
- Its stored data remains until I delete it.
- I can enable it again and resume the same journey.
- The step finishes with AI off.

### APP-07. Uninstall a plugin

As an everyday user, I want to uninstall a plugin, so that its UI and logic are removed.

Acceptance:

- Uninstall asks whether to keep or delete the plugin's data. Risk: high (irreversible)
- Keeping data means a later reinstall can resume.
- The step finishes with AI off.
- Delete data too first shows what APP-08 removes and asks me to confirm. Risk: high (irreversible)

### APP-08. Delete plugin data

As an everyday user, I want to delete a plugin's data on purpose, so that what that plugin saved is gone from this machine.

Acceptance:

- I can delete data from the installed plugin, or after uninstall if I chose to keep it.
- The app states what will be removed before I confirm. The plugin supplies those lines. When it does not, the app says that the plugin's saved data and its progress go, and that nothing outside this computer changes. Risk: high (irreversible)
- The step finishes with AI off.

## Plugin workspace

### APP-09. Start a journey

As an everyday user, I want to open an installed plugin and start its journey, so that I have one place to do the migration.

Acceptance:

- Starting shows the plugin's first step, not a blank shell.
- The app records that the journey is in progress.
- The step finishes with AI off.

### APP-10. Pause a journey

As an everyday user, I want to pause and quit in the middle of a long step, so that I can stop when I am tired.

Acceptance:

- Pause keeps the current phase and the progress that plugin has already committed.
- Quitting the app is a pause. I am not asked to finish the phase first.
- The step finishes with AI off.

### APP-11. Resume after a restart

As an everyday user, I want to reopen the app and land back on the same step, so that a reboot does not restart the migration.

Acceptance:

- Given I paused or the app was closed, the next launch offers to resume the in-progress journey.
- Resume opens the same plugin and phase I left.
- The step finishes with AI off.
- With two journeys paused, launch offers the last one used and lists the other.
- When the paused journey's plugin is off or waits on a permission line, launch offers to turn it on or approve; when it is uninstalled, no resume is offered.
- Given Settings says When a move is paused: Resume, launch opens the last used journey with no question, unless its plugin is off or waits on a permission line; Go to the catalog opens the catalog; Ask me, the default, offers to resume.
- The resume offer says where in Settings to stop it asking.
- With Go to the catalog chosen, the paused journey is kept, and opening its plugin later goes back to the same phase.

### APP-23. Step help

As an everyday user, I want each step to explain itself, so that I know what it is, what I do, and what the plugin will not do, without asking anyone.

Acceptance:

- A plugin's overview and each of its steps can show a short help strip. The plugin writes the text. The app draws it the same way in every plugin.
- On a step with its own pane, the strip sits at the top of that pane, under the step title. On a page without one, it sits under the page header.
- The help is on screen with AI off. It is not the assistant, and an assistant answer sits beside it, not in its place.
- I can hide the help for one step, and only that step. Hidden stays hidden after a restart, until I choose "About this step" to bring it back.
- The help text ships with the plugin and changes when the plugin updates (APP-05). An update does not unhide help I hid.
- The step finishes with AI off.

### APP-24. Guide document

As an everyday user, I want a service guide drawn the same way in every plugin, so that sections and links work wherever a plugin supplies them.

Acceptance:

- A plugin can supply a guide as ordered sections. The app draws it. The plugin writes the sections. This is separate from the step help strip (APP-23).
- A guide can hold more than one task, such as changing the email and closing the account. Each task is a tab, and each tab is a guide of its own, drawn as below: sections or a note, its link buttons, and its sources. The plugin names the tasks and writes their sections, says which one opens first and which one, if any, is marked suggested, and says whether I may add tasks of my own. A task I add is a tab after the plugin's, drawn the same way. The tab I chose is forgotten when I leave the guide.
- Each section has a heading and text. The text is a paragraph, or a list of steps shown with numbers. The guide may add one or more link buttons on that section, or none. Each button's label and address come from the guide. I can collapse a section. A collapsed section still shows how many steps and links it holds. Collapse is forgotten when I leave the guide.
- A link button opens its address in my web browser. The guide stays where it was.
- A guide can list its sources under the last section, with the date they were checked. A source shows as a named link. Holding the pointer on it, or moving to it with the keyboard, shows its whole address. It opens in my web browser, and the guide stays where it was. A guide with no sources shows no list.
- When a plugin supplies one pasted note instead of sections, the app draws that note in the same place. The plugin decides which of the two is shown.
- The guide is on screen with AI off. It is not the assistant.
- The shipped guide text ships with the plugin and changes when the plugin updates (APP-05).
- The step finishes with AI off.
- Link buttons and sources may be https or mailto; any other address shows as plain text. Risk: high (outside input)
- A task I added stays after I leave the guide and after a restart.

### APP-25. Fit the window I choose

As an everyday user, I want the app to fit whatever window I give it, so that I can use it on a small laptop or beside another window.

Acceptance:

- The window can be as small as 800 by 560 and as large as the screen. At any size in between, nothing is cut off, hidden behind something else, or overlapping.
- Below about 1100 wide, the sidebar narrows, a part page's steps move into a row above the open step, the overview's blocks stack in one column, and a list sits above the item it opens.
- When a page is taller than the window, the page scrolls, and the sidebar stays where it is.
- Text wraps instead of running out of its box. A wide table scrolls sideways inside its box, not the whole page.
- Dialogs and the assistant panel fit inside the window.
- Every plugin page follows the same rules. The app supplies them, so a plugin does not draw its own.
- It works the same with AI off.
- Above the breakpoint, I can drag the edge between a list and the item it opens, between Tell's people and the message, and the assistant panel's edge, to widen either side. A list stays 240 to 600 wide with its item never narrower than 480, and the assistant panel 280 to 600 with the page keeping 720.
- Each screen keeps the width I dragged after a restart. A double-click on the edge, or Enter on it, puts the width back. The edge works from the keyboard and is read aloud with its width.
- I can collapse the sidebar to a rail of icons, with the button at the start of the status bar, Ctrl+B, or F9, and expand it again. Each icon names its place on hover, and the sidebar stays as I left it the next time the app opens.

### APP-37. Hand a list from one plugin to another

As an everyday user, I want to pass a list I built in one plugin to another, so that I do not type it twice, and neither plugin reaches the other's data.

Acceptance:

- A plugin can offer a hand-over to another installed plugin, such as Uplink's services to Downlink (GM-33, DR-05). The offer names the plugin it goes to. It is shown only when that plugin is installed and on.
- Before anything goes, I see exactly what will be passed, item by item and field by field, and I can leave items out. Nothing is passed until I approve. Risk: high (workspaces)
- Once I approve, the app says how many items went and offers to open the receiving plugin. The receiving plugin says how many were new.
- The app passes a copy. The receiving plugin gets only what I approved, once. Neither plugin can read the other's storage, then or later (APP-28). Risk: high (workspaces)
- Each plugin declares, at install, what it can send and what it can receive (APP-04). A hand-over outside what was declared is refused. Risk: high (workspaces)
- A hand-over is local. Nothing leaves the machine.
- The step finishes with AI off.
- If the receiving plugin is turned off or uninstalled between the preview and approve, the hand-over is refused and nothing passes. Risk: high (workspaces)

## AI assistant, off by default

These stories are the opt-in. They are not required for APP-01 through APP-11.

### APP-12. Turn AI on later

As an everyday user, I want to turn the assistant on from settings after I have already started, so that AI is a choice I make when I understand it.

Acceptance:

- Settings has an AI control that is off on a fresh install.
- Turning it on does not reset plugin progress.
- Turning it off again leaves the plugin usable. Text I have already edited by hand stays edited.
- With the control off, no model is downloaded and no cloud AI account is required.

### APP-13. Download a recommended local model

As an everyday user, I want the app to download a recommended local model, so that I do not install a separate program to try the assistant.

Acceptance:

- This download is offered only after I turn AI on and accept the local default.
- I see the download size before it starts, and progress while it runs.
- Before it starts, I also see how much memory the model needs and which sites the files come from.
- I can cancel the download. Canceling leaves AI off or returns me to the choice, and the plugin keeps working.
- If I quit during the download, it carries on from where it stopped next time.
- A file that does not match what the app expects is refused. Risk: high (outside input)
- When it is done, the model appears in the Model list, and the app has checked that it answers.
- I can remove a downloaded model to get the space back. The plugin keeps working.
- The plugin's journey is still completable if I never start this download.
- A file that fails its check is deleted, and a retry is offered. Risk: high (outside input)
- When the machine has less memory than the model needs, I am warned, not blocked.

### APP-14. Cloud model as a further opt-in

As a power user, I want a cloud model to be a separate choice, so that local stays the default.

Acceptance:

- Choosing cloud requires an explicit second confirmation. It is not preselected. Risk: high (privacy)
- The confirmation says that prompt contents leave the machine. Risk: high (privacy)
- I can switch back to local, or turn AI off, without losing plugin progress.
- I set the service's https address, the model, and my API key. Any service with an OpenAI-compatible API works.
- The key is kept in the system keychain and is never shown again. I can remove it. Risk: high (privacy)
- A cloud model is set up alongside local models, not instead of them. Connecting one changes no model in use. It sends one fixed test message and nothing I asked.
- If the service refuses, I see what it said, without my key. Risk: high (privacy)
- A connected cloud model is in the Settings model list and the panel's list. Where it runs follows the model in use.
- The confirmation comes the first time I choose a model at each address, so a new address asks again.
- An http address is allowed for a server on this computer or my own network, as for Ollama (APP-17). Risk: high (privacy)
- A refusal never shows any part of my key.
- A part of a key is any 4 or more of its characters in a row.
- The app does not check a key's shape. The service's answer decides.

### APP-44. Connect Claude

As a power user, I want to connect my Claude account by its API key, so that a plugin can use Claude and its web tools where they help.

Acceptance:

- Claude (Anthropic) is a named cloud model in Settings, under Assistant, beside the OpenAI-compatible services of APP-14. It is the one named vendor.
- Choosing it asks the same second confirmation as APP-14, and also says that Claude's web search and page reading run on Anthropic's side, where Claude chooses the searches and pages.
- I paste my API key. It is kept in the system keychain and never shown again. I can remove it. Connecting sends one fixed test message and nothing I asked. Risk: high (privacy)
- If Claude refuses, I see what it said, without my key. Risk: high (privacy)
- Without my key means no 4 or more of its characters in a row, as in APP-14.
- Settings shows what this app has spent on Claude, by month, counted from Claude's replies, and says the Claude console is the true bill. Risk: high (money)
- Claude's web tools are used only by a plugin's fixed request, such as Uplink's Guides tab (GM-37) or Find and Check (GM-29), never by chat. They are an exception to APP-32: Claude chooses what it reads. What a page says is still only text, and cannot change plugin data or start anything. Risk: high (outside input)
- A plugin lists Claude's web search like any tool line (APP-33), with what it sends, so Ask each time, Allow, and Off apply to it.
- Removing the key or switching to another model leaves every plugin's data, and the guides already found, as they were.
- Spend shows in dollars from the app's price table, web search fees included, by my local calendar month. Risk: high (money)
- A cut-off reply with no usage adds its estimate, marked as an estimate.
- Claude is one fixed model; removing the key keeps the spend history.
- Ask each time covers the plugin's fixed request; the run's cap, not the line, limits Claude's own searches.
- A key Claude refuses is not kept. Risk: high (privacy)
- Ask each time for a request to Claude also says that Claude may search the web and read pages with words from it. Risk: high (privacy)
- With Claude's key removed, a plugin's request to Claude says Claude is not connected, and goes to no other model. Risk: high (privacy)

### APP-15. Close the assistant panel

As an everyday user, I want to close the assistant panel, so that I can focus on the plugin.

Acceptance:

- Closing the panel does not change the plugin's phase, data, or available actions.
- Opening it again restores the panel for the plugin that is active.
- With AI off, the panel is not shown and there is no empty placeholder blocking the plugin UI.
- With AI on, a button in the window's top right corner opens and closes the panel. It stays in the same place either way, and its icon shows which: outlined is closed, and filled is open. With AI off, there is no button.

### APP-16. Plugin tools stay additive

As an everyday user, I want each plugin's assistant to know about that plugin only, so that help matches the screen I am on.

Acceptance:

- With a plugin active and AI on, the assistant's context is that plugin.
- Every action the assistant offers has a matching control in the plugin UI that works with AI off.
- Switching plugins switches the assistant context and does not carry the previous plugin's data into the new one. Risk: high (privacy)

### APP-29. A helper built for each plugin

As an everyday user, I want the assistant to act as a helper for the plugin I am in, so that it knows that journey without each plugin bringing its own AI.

Acceptance:

- The assistant is part of the app. A plugin brings no runner and no model of its own.
- Each plugin supplies the instructions that make the assistant about that journey. What I ask is added to them, whether I typed it or pressed a button such as Explain.
- I can read those instructions in the panel. I cannot edit them there.
- A conversation belongs to its plugin. It is kept while the app is open, including when I close and reopen the panel (APP-15).
- A conversation is never written to disk, and it is not in a backup. Quitting the app ends it. Risk: high (privacy)
- With AI off, there is no panel and no conversation.
- A reply is laid out in paragraphs, bold words, headings, lists, and tables. It holds no working links, images, or controls. Risk: high (outside input)

### APP-30. A plugin recommends a model

As an everyday user, I want a plugin to tell me which model suits it, so that I do not have to know which one to pick.

Acceptance:

- A plugin can name one model from the app's own list. It cannot name a model or an address outside that list. Risk: high (outside input)
- If I have AI on, no model is picked, and that model is not downloaded, the panel shows its name, why it is suggested, its size, and Download. Once I pick a model, such as one from Ollama, the suggestion is not shown.
- Nothing downloads until I press Download. The download works as in APP-13, and I can cancel it.
- I can dismiss the suggestion. The plugin and any other model keep working.
- The suggestion is a fixed part of the panel, not words from a model. Nothing a model writes can start a download. Risk: high (outside input)
- With AI off, nothing is shown.

### APP-31. Switch models from the chat

As an everyday user, I want to change the model from the assistant panel, so that I can try another without leaving my work.

Acceptance:

- The panel shows which model is in use.
- The list holds only models that are downloaded and configured.
- A change applies to the plugin I am in. Other plugins keep theirs. A plugin with no choice of its own uses the default from Settings (APP-17).
- Choosing a cloud model for the first time asks for the confirmation in APP-14. Risk: high (privacy)
- Changing the model does not change plugin data or end the conversation.
- Moving to a cloud model, or to one at another address, starts fresh. Earlier messages stay on screen but are not sent, and the panel says so. Risk: high (privacy)

### APP-32. Connect a tool of my own

As a power user, I want to connect tool servers I run myself, so that the assistant can reach the web with the setup I chose.

Acceptance:

- The setting is in Settings, under Assistant, Advanced. Nothing is connected until I add one. The app does not install, start, or set up a server.
- I can connect more than one server. Each shows its address, whether it answers, and how many tools it has. A server on another computer says that what is sent goes there.
- I give only the address. I do not pick a tool or write what is sent here.
- A model cannot call a tool or choose what it reads. A plugin's fixed steps make every call. Risk: high (outside input)
- A reply that used a tool says which, and says when the tool gave back nothing to read.
- What a tool returns is only text for the assistant. It cannot change plugin data, start a download, or save anything. Risk: high (outside input)
- With no server connected, the assistant says what needs a tool, and everything else works.
- A tool server speaks MCP over HTTP.

### APP-33. Decide what a plugin may use

As a power user, I want to choose which tools each plugin may use, so that a plugin reaches only what I allowed.

Acceptance:

- A plugin says what it can use in plain words, such as "Search the web" or "Read a web page", with what each one sends and how many times. It does not name a tool or a server.
- These lines are optional. I see them before installing (APP-04), and a line an update adds starts as Ask each time, and does not turn the plugin off.
- On the plugin's page in the Catalog, each line has a choice: Ask each time, Allow, or Off. Ask each time is selected until I change it.
- Each plugin has its own choices. Changing one does not change another.
- The app finds a tool on my servers that fits each line, and shows which. When more than one fits, or it is not sure, I pick. When none fits, the line says so.
- With Ask each time, I see exactly what will be sent and to which server before anything is sent, and I can say no. A later step that depends on an earlier one asks when its text is known. Risk: high (privacy)
- With Off, or with nothing that fits, the buttons that need it say so, and the plugin still works.
- A plugin's fixed steps stay within what its line says. A page a tool read cannot add a call. Risk: high (outside input)
- The step finishes with AI off.

## Settings

### APP-17. AI settings

As a power user, I want settings for AI on or off, local or cloud, and which model, so that I can change my mind later.

Acceptance:

- The controls match APP-12, APP-13, and APP-14.
- Changing model does not delete plugin data.
- The model chosen here is the default. A plugin can use its own (APP-31).
- Marked Advanced, I can set the address of an Ollama on another computer. The app then says that what I ask goes to that address. Unless the address is on this computer or my own network, it must use https. My own network means the address resolves into a private IPv4, link-local, IPv6 unique-local, or 100.64.0.0/10 range. Risk: high (privacy)
- Link-local includes IPv6 fe80::/10, and localhost, 127.0.0.0/8, and ::1 count as this computer. Risk: high (privacy)
- The step is reachable with a journey already in progress.

### APP-18. Storage location

As a power user, I want to see where plugin data is stored and to choose a folder, so that I control the disk that holds plugin data.

Acceptance:

- The current location is shown in plain text.
- Moving the folder moves existing plugin data or tells me clearly if I need to pause journeys first.
- The default location works without me picking a folder.
- If the folder I chose is not there when the app opens, such as an unplugged disk, the app says so and does not start empty. Risk: high (irreversible)
- The step finishes with AI off.
- If the app quits or crashes during the copy, the next launch opens the old folder and removes the partial copy. Risk: high (irreversible)
- Before copying, a folder that is not empty is refused, unless it is a Freeorbit data folder, which is offered to use; a disk without space is refused. Risk: high (irreversible)

### APP-19. Advanced settings

As a power user, I want the app's technical settings in one place of their own, so that the everyday settings stay short.

Acceptance:

- Settings, under About, has an Advanced group. It holds the app's own advanced settings, and says so when there are none yet.
- There is no app-wide advanced toggle. Each plugin decides how it shows its own advanced options. A plugin shows them where they belong, marked with an Advanced tag, so the everyday user can pass them by.
- The step finishes with AI off.

### APP-45. Find a setting

As an everyday user, I want Settings in a few named sections, so that I find a setting without scrolling a long page.

Acceptance:

- Settings has a list of sections on its left: General, Appearance, Assistant, Data, Updates, and About. It opens on General.
- Each section is one short page beside the list, and has its own address, so a link from elsewhere opens it: the resume offer opens General, and a model download or "Turn the assistant on" opens Assistant.
- Picking a section changes nothing else; every setting applies as before.
- About shows the licence, freeorbit.org, the source code, and where to report a problem; each opens in my browser.
- Below the breakpoint, the sections sit above the page.
- The step finishes with AI off.

### APP-48. Add Freeorbit to the app menu

As an everyday user who runs the AppImage, I want Freeorbit in my desktop's app menu with its own icon, so that I find and start it like my other apps.

Acceptance:

- Settings, General has an App menu row, shown only when the app runs from an AppImage on Linux. The Windows setup makes its own shortcuts.
- Add to the app menu writes one menu entry and the app's icon, in my home folder's standard places, pointing at the AppImage I am running. Nothing is written before I ask, and nothing anywhere else. Risk: high (privacy)
- Once added, the row says Freeorbit is in the app menu, with Remove, which takes the entry and the icon away again.
- If I move or rename the AppImage, the row says the entry points at the old place, with Update, which points it at this one.
- While the entry is there, the desktop shows Freeorbit's icon for the open window, not a generic one.
- Deleting the AppImage leaves the entry until I remove it, so the site's uninstall note says to remove it first.
- The step finishes with AI off.

### APP-22. Appearance

As an everyday user, I want to choose light or dark and an accent, so that the app is comfortable to look at and every plugin matches.

Acceptance:

- The choice is in Settings.
- Light and Dark are both available. Dark is selected until I change it.
- I can pick one accent from a small built-in set: Blue, Sage, Violet, and Amber. Amber, the accent on the frames, is selected until I change it.
- The selected accent is named next to the swatches, so the choice does not rely on color alone.
- The shell and the open plugin use that appearance and accent.
- The choice is still in effect the next time I open the app.
- Changing it does not change plugin data, a journey, or whether AI is on.
- The step finishes with AI off.
- Importing a theme is not part of this step. More appearance choices are APP-26.

### APP-26. Make the app look my way

As an everyday user who likes to adjust my desktop, I want to choose the app's color scheme, density, font, and corners, so that it feels like the rest of my desktop and is easy on my eyes.

Acceptance:

- The choices are in Settings, under Appearance, next to Light or Dark and the accent from APP-22.
- Color scheme: I pick one of the look's built-in schemes, and its first is selected until I change it. The Freeorbit look has Nebula, a calm night sky. The Breeze look has Breeze, with neutral greys, and Sage, with greys tinted green. Each scheme has a light and a dark version, and Light or Dark from APP-22 picks which one I see. The accent stays my own choice on any scheme.
- Density: Comfortable or Compact. Comfortable is selected until I change it. Compact puts more rows on a screen.
- Font: the bundled Noto Sans or my system's font. Noto Sans is selected until I change it. A text size of Small, Normal, or Large. Normal is selected until I change it.
- Corners come from the look (APP-39). Each built-in look offers Square, its own, or Round, and its own is selected until I change it.
- Each choice is named in words, so it does not rely on a picture or a color alone.
- A choice applies to the whole app as soon as I make it, with no Apply button. The shell and the open plugin both follow it.
- "Reset to defaults" puts every appearance choice back, including Light or Dark and the accent.
- At every combination of choices, text keeps enough contrast to read, and every screen still fits the window as APP-25 asks.
- The choices are still in effect the next time I open the app.
- Changing them does not change plugin data, a journey, or whether AI is on.
- The step finishes with AI off.
- Making, editing, or importing my own color scheme is not part of this step; community themes are APP-40 to APP-43. Neither is picking any installed font, or setting spacing and corners with a slider.
- Reduce motion: Off or On, and it follows my system's setting until I change it. With it on, nothing slides, rises, or draws itself; colors still change and progress still shows.
- Solid panels: Off or On, and Off until I change it. With it on, the look's sky and glass are off: the page is one plain colour, and panels, the sidebar, the page head, and the status bar are solid, with nothing showing or blurring through them. Lists, menus, and dialogs look as before, and nothing on a screen moves. A look with no glass, such as Breeze, says so beside it.

## Looks and themes

A **look** sets how every piece is drawn: corners, borders and shadows, the spacing rhythm, how each control is drawn, the icon set, and motion. A **theme** sets the colors a look uses: the greys, light and dark, and the status colors. **My preferences** sit on top of both: the accent, density, text size, and font. A look changes how pieces are drawn, never where they are or what a screen holds (D-DS-030). Community looks and themes are data, never code (D-DS-030).

### APP-39. Choose a look

As an everyday user, I want to choose how the whole app is drawn, so that it feels like my desktop now and can feel like something new later.

Acceptance:

- Settings, under Appearance, has a Look choice above the theme and my preferences.
- The built-in looks are Freeorbit, the app's own, and Breeze, in the style of KDE Plasma. Freeorbit is selected on a new install until I change it. Looks I installed are listed after the built-in ones.
- Each look is named in words, with a small picture of it, so the choice does not rely on the picture alone.
- A look sets corners, borders and shadows, spacing, how each control is drawn, the icon set, and motion. A look may offer a few variants of its own, such as Breeze's Square, Breeze, and Round corners (APP-26).
- A look never moves, hides, or adds anything on a screen. Every screen holds the same things in the same order in every look.
- Each look offers its themes, with a light and a dark version each. Light or Dark (APP-22) picks which one I see.
- My accent, density, text size, and font stay mine when I change the look or the theme. A look that cannot show one of them says so beside it.
- The choice applies at once to the shell and every plugin, with no Apply button and no change to any plugin.
- At every combination of look, theme, and my preferences, text keeps enough contrast to read, and every screen fits the window as APP-25 asks.
- "Reset to defaults" puts back Freeorbit, its default theme, and the defaults of APP-22 and APP-26.
- The choice is still in effect the next time I open the app. It does not change plugin data, a journey, or whether AI is on.
- The step finishes with AI off.
- Reset to defaults keeps every look and theme I installed or loaded; it only stops using them.
- Each look draws the window's title bar, with the window's buttons in the page's header row. Under Appearance, Use the system title bar shows my system's own frame instead, from the next time the app opens.
- On macOS the system always draws the window's frame, so Use the system title bar is not offered there.
- Changing the title bar says, beside the choice, that it applies the next time the app opens.

### APP-40. Find and install a community look or theme

As an everyday user, I want to browse looks and themes other people made and install one, so that I can make the app my own without risk.

Acceptance:

- The catalog has Looks and themes beside Plugins, with the same list and detail layout (APP-03).
- Each entry shows its name, its author, a picture of it, whether it is a look or a theme, which looks a theme is for, and the date it was last checked.
- The detail says, in plain words, that a look or theme holds settings only: it cannot run code, reach the internet, or read my data. It asks for no permissions.
- Install puts it in Settings, under Appearance, and does not switch to it. Using it is my choice there (APP-39).
- A look or theme that is not well formed, or whose text would not keep enough contrast, is refused before install, with one plain sentence saying why. Risk: high (outside input)
- Browsing and installing send nothing about me. Only the catalog's own address is reached, as for plugins. Risk: high (privacy)
- The step finishes with AI off.
- A look or theme needs WCAG 2.2 AA contrast: 4.5:1 for text, 3:1 for large text and controls.
- A file with an unknown key, or over 256 KB, is refused. Risk: high (outside input)
- Removing a look removes the themes installed for it, and a theme for a look I do not have is offered only with that look.

### APP-41. Update or remove a community look or theme

As an everyday user, I want installed looks and themes to stay current, and to remove one I no longer want, so that my list stays tidy.

Acceptance:

- An update to an installed look or theme shows in the catalog as for plugins (APP-05). It does not install until I say so.
- An update that would fail the checks of APP-40 is not offered, and the version I have keeps working.
- Removing the look I use puts back Freeorbit, the default look, and says so. Removing a theme I use under a community look keeps that look with its own default theme. My accent, density, text size, and font stay.
- Removing deletes nothing else: no plugin data, no journey, no other setting.
- The step finishes with AI off.
- Looking for updates to my looks and themes sends nothing about me, not even which ones I have.
- If installing an update stops partway, the version I had is still installed and still in use.
- If an app update tightens the checks and a look I installed no longer passes, it is set aside: Freeorbit, the default look, comes back with one sentence why, and the look works again when a version that passes comes.

### APP-42. A look or theme cannot harm me

As an everyday user, I want certainty that a look or theme from someone I do not know cannot spy on me or break the app, so that trying one is safe.

Acceptance:

- A look or theme is a file of named values that Freeorbit checks. It holds no code, no style rules of its own, and no addresses. Risk: high (outside input)
- It cannot load anything from the internet: no pictures, no fonts, no style sheets. A font it names must be one Freeorbit bundles or one on my computer, and the app falls back to Noto Sans when it is not there. Risk: high (outside input)
- A value outside what Freeorbit allows, such as a size that would push a screen past the window, is refused with the reason. Risk: high (outside input)
- If a look or theme still makes a screen unreadable, I can always get back: Reset to defaults stays reachable, and starting the app with my appearance reset is in Advanced.
- No look or theme can change what a screen says, hide a warning, or change a button's words. Risk: high (outside input)
- The step finishes with AI off.
- If the app's own copy of an installed look is changed or deleted outside the app, the next launch shows Breeze and says why; the look stays listed to install again.
- A look whose sizes push a screen past the window at any text size the app offers is refused at install.

### APP-43. Make my own look or theme

As a person who likes to make things for others, I want a documented format and a way to try my look or theme before I share it, so that I can make one that works.

Acceptance:

- The format is documented in one place: every value a look or theme can set, its allowed range, and its default.
- A check, run on my file, says each thing that is wrong in one plain sentence, including too little contrast, before I share it.
- Marked Advanced, I can load a look or theme from a file on my computer to try it, and it shows as "Not from the catalog" until I remove it. Risk: high (outside input)
- Sharing it through the catalog is reviewed as plugins are. The app itself never uploads anything.
- The step finishes with AI off.
- A file with too little contrast or a value out of range is refused, as a catalog one is, with the check's sentences.
- The app keeps the copy it checked: changing or deleting my file changes nothing until I load it again.
- A file with the same name as a catalog look I installed is listed beside it, marked "Not from the catalog"; neither replaces the other.
- Removing a look or theme I loaded from my computer leaves my file on my computer as it was.
- Loading or removing a look or theme from my computer changes no plugin data, no journey, and no other setting.

## Updates, backup, recovery

### APP-20. Update the app

As an everyday user, I want the app to tell me when an update exists, so that I can install it without losing a journey.

Acceptance:

- An update does not discard in-progress journeys. Risk: high (irreversible)
- If a journey must be paused to update, the app says so and pauses it.
- The step finishes with AI off.

### APP-21. Back up and recover

As an everyday user, I want to back up the app's local data and recover it, so that a disk failure does not erase plugin data.

Acceptance:

- Backup includes plugin progress and settings. It does not include my password or app password in plain text. Risk: high (privacy)
- Recover on a fresh install restores the journey to the same phase. Risk: high (irreversible)
- The step finishes with AI off.
- The backup holds no API keys, and lists each key to reconnect; it holds the Claude spend record. Risk: high (privacy)
- The passphrase has at least 12 characters, and both entries must match.
- The 12 are counted as typed, one per character, and nothing is trimmed from either end.

### APP-34. Build a version

As the maintainer, I want pushing a version tag to build the installers, so that every release is built the same way, on clean machines, from a known commit.

Acceptance:

- A tag `vX.Y.Z` on `main`, or on a `release/X.Y` branch, builds the Linux AppImage and the Windows NSIS setup for that version. Nothing else starts a release build. Risk: high (irreversible)
- Each build also makes the macOS app for Apple Silicon, as a disk image and a packed app for the updater, and launches it once on the build machine. A release takes both. Its failure does not stop the others' build, but a release or pre-release without it is not staged.
- The version is kept in one place. A version bump updates every copy, and the build stops when a copy or the tag disagrees. Risk: high (irreversible)
- The checks run with `pnpm check` before a pull request, and again on GitHub for each pull request and each merge to main, in the Check workflow. The build does not repeat them.
- Releases are cut from `main`. A `release/X.Y` branch is cut from a tag only when a fix must ship while `main` has moved on.

### APP-35. Sign and stage a release

As the maintainer, I want a finished build signed and kept as a draft release, so that I can look it over before anything reaches users, and the signing key is never handled by hand.

Acceptance:

- The update files are signed with the app key, held as a CI secret that a release job reads only after I approve the run. Risk: high (privacy)
- The key stays outside the repo and out of build logs. Risk: high (privacy)
- The draft holds the installers, their signatures, the update feed file, and the release notes for that version from the changelog.
- The release notes name the systems the release runs on, so a user on an older system learns it before downloading.
- A failed build leaves no draft, so a feed file never names a file that is not there. Risk: high (irreversible)

### APP-36. Try a pre-release

As the maintainer, I want to build a release candidate the same way as a release, so that I and testers can try it before it reaches everyday users.

Acceptance:

- A tag `vX.Y.Z-rc.N` builds and signs like a release, and is marked as a pre-release.
- A pre-release never goes into the update feed. It is installed by hand.
- A copy installed from a pre-release updates to the final version once that is published.

### APP-27. Publish a release

As the maintainer, I want to publish a draft I have tried as a GitHub release, so that testers can download it before the app can update itself.

Acceptance:

- One step publishes a staged draft, after a check that it holds each installer, their signatures, the Mac disk image, and its notes, plus `latest.json` for a release. Risk: high (irreversible)
- A pre-release is published as a pre-release. A release keeps its signed `latest.json` attached, though no app reads it yet.
- Until the update address is set (APP-38), the notes say that this version does not update itself, and that the next one is installed by hand.

### APP-38. Serve updates

As the maintainer, I want the app to find its updates at one address, so that every update reaches users the same way.

Acceptance:

- One step copies a published release's installers, signatures, and update feed to the host the app reads.
- The feed is written last, so it never names a file that is not there. A failed upload leaves the previous feed in place.
- The app's update address and public key are set for that host. It waits on the host, and on the repo going public.
- A copy built before the address was set cannot update itself, and is installed again by hand.

### APP-49. Remove my saved sign-ins

As an everyday user leaving Freeorbit, I want to remove every sign-in it saved in my system's keychain, so that nothing of mine stays behind when I uninstall it.

Acceptance:

- Settings, Data has a Sign-ins row: how many sign-ins Freeorbit saved in this computer's keychain, with Remove all. With none saved, it says so, and Remove all is off.
- Remove all first lists what goes by name, such as Uplink's Gmail app password and the Claude key, and what stops working until I sign in again. Nothing is removed until I confirm. Risk: high (irreversible)
- Only the entries Freeorbit saved go, from the list it keeps of them. Nothing else in the keychain is touched. Risk: high (privacy)
- My data folder, my progress, and my settings stay. Only the sign-ins go.
- A sign-in the keychain will not remove, as when it is locked, is named with what to do, and the others are still removed.
- The site's uninstall note says to remove sign-ins first, on Windows and Linux.
- The step finishes with AI off.

## Support

### APP-47. Support Freeorbit

As an everyday user, I want a quiet way to support Freeorbit, and to be asked rarely, so that I can help keep it free without being nagged.

Acceptance:

- Settings, About, has a Support group: GitHub Sponsors, Liberapay, and Ko-fi, each opening in my browser; a switch, Ask once a year; and I already gave. Nothing in the app is locked for anyone who does not give.
- The yearly notice is a quiet card in the sidebar, above Settings, on any page; it covers nothing, and never shows in the setup or on first run. With the sidebar folded, it is its heart alone.
- The first notice comes only once both hold: 30 days since the first run, and a plugin job has run to its end, such as a copy or a scan. After that, it comes at most once in any 365 days.
- The card has Support Freeorbit, which opens Settings, About, Support, with the three links; Not now, which hides it for a year; and I already gave. Clicking the heart in the folded sidebar is Support Freeorbit.
- I already gave, in the card or in About, ends the notice for good, and About then thanks me. It can be undone in About.
- Ask once a year is on for a new install, and turning it off ends the notice until I turn it on again.
- Whether and when the notice shows is decided on this computer: the app sends nothing and checks nothing online to decide it. Risk: high (privacy)
- The links are the same as the site's and the README's.
- The step finishes with AI off.

## Community plugins

Not built yet, and no chunk holds this. It waits on open source and a sandboxed plugin format. See Q-075 in [open-questions.md](../log/open-questions.md).

### APP-28. Install a community plugin

As an everyday user, I want to add a plugin someone else wrote, so that I can leave a service the built-in plugins do not cover, without trusting that author with the rest of the app.

Acceptance:

- A community plugin is marked as not from Freeorbit, wherever it appears, and I see what it asks for before it installs, as in APP-04.
- It cannot reach another plugin's data, or anything its approved lines do not name. Risk: high (workspaces)
- It updates without an app update. A new permission line keeps it off until I accept the line, as in APP-05.
- If a plugin is revoked as harmful, the app turns it off and tells me why, and my data stays until I delete it. Risk: high (outside input)
- Looking for plugins, their updates, and revocations is a network call, so it stays off until I allow it.
- The step finishes with AI off.
