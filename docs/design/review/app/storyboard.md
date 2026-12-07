# App screens: storyboard

Written by `wf design storyboard` from [the screen list](../../../app/design/screens.md). Do not edit it by hand. The frames are in the order a user meets them, two to a row. Open a picture for its full size, and read what it shows in the list under its grid.

Contents: [Catalog](#catalog) (14) · [First-run setup](#first-run-setup) (6) · [Settings](#settings) (9) · [Assistant](#assistant) (16) · [Data and updates](#data-and-updates) (13) · [Hand-over](#hand-over) (3) · [Gallery](#gallery) (39)

## Catalog

<table>
<tr>
<td width="50%" valign="top"><a href="catalog/app-privacy.png"><img src="catalog/app-privacy.png" alt="app-privacy" width="100%"></a><br><b>1. app-privacy</b><br>APP-01, APP-02, APP-21</td>
<td width="50%" valign="top"><a href="catalog/app-launch.png"><img src="catalog/app-launch.png" alt="app-launch" width="100%"></a><br><b>2. app-launch</b><br>APP-21</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-catalog-install.png"><img src="catalog/app-catalog-install.png" alt="app-catalog-install" width="100%"></a><br><b>3. app-catalog-install</b><br>APP-03, APP-04</td>
<td width="50%" valign="top"><a href="catalog/app-catalog.png"><img src="catalog/app-catalog.png" alt="app-catalog" width="100%"></a><br><b>4. app-catalog</b><br>APP-09, APP-11</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-support-card.png"><img src="catalog/app-support-card.png" alt="app-support-card" width="100%"></a><br><b>5. app-support-card</b><br>APP-47</td>
<td width="50%" valign="top"><a href="catalog/app-support-rail.png"><img src="catalog/app-support-rail.png" alt="app-support-rail" width="100%"></a><br><b>6. app-support-rail</b><br>APP-47</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-catalog-rail.png"><img src="catalog/app-catalog-rail.png" alt="app-catalog-rail" width="100%"></a><br><b>7. app-catalog-rail</b><br>APP-25</td>
<td width="50%" valign="top"><a href="catalog/app-catalog-off.png"><img src="catalog/app-catalog-off.png" alt="app-catalog-off" width="100%"></a><br><b>8. app-catalog-off</b><br>APP-06</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-resume.png"><img src="catalog/app-resume.png" alt="app-resume" width="100%"></a><br><b>9. app-resume</b><br>APP-11</td>
<td width="50%" valign="top"><a href="catalog/app-confirm-uninstall.png"><img src="catalog/app-confirm-uninstall.png" alt="app-confirm-uninstall" width="100%"></a><br><b>10. app-confirm-uninstall</b><br>APP-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-confirm-delete-data.png"><img src="catalog/app-confirm-delete-data.png" alt="app-confirm-delete-data" width="100%"></a><br><b>11. app-confirm-delete-data</b><br>APP-08</td>
<td width="50%" valign="top"><a href="catalog/app-catalog-tools.png"><img src="catalog/app-catalog-tools.png" alt="app-catalog-tools" width="100%"></a><br><b>12. app-catalog-tools</b><br>APP-33</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-catalog-new-permission.png"><img src="catalog/app-catalog-new-permission.png" alt="app-catalog-new-permission" width="100%"></a><br><b>13. app-catalog-new-permission</b><br>APP-05</td>
<td width="50%" valign="top"><a href="catalog/app-not-found.png"><img src="catalog/app-not-found.png" alt="app-not-found" width="100%"></a><br><b>14. app-not-found</b><br>APP-10</td>
</tr>
</table>

1. **app-privacy** (APP-01, APP-02, APP-21). First run, one full screen, no shell.
   - Four promises, then "Continue" to the setup (APP-46)
   - A "Restore from a backup" link
   - The same promise opens again from Settings; no model prompt
2. **app-launch** (APP-21). Launch while the app's state loads, with no shell.
   - A loading Placeholder: "Opening Freeorbit…" (39c)
3. **app-catalog-install** (APP-03, APP-04). Catalog with nothing installed.
   - Built in: Uplink, selected, and Downlink, each "Not installed"; then Coming later
   - Detail: description, and the Built in, version, and Works without AI pills
   - "What it will use": each line's reach, a Decline button, and its word
   - Install and Not now; installing does not turn the assistant on
4. **app-catalog** (APP-09, APP-11). Catalog with Uplink installed.
   - Installed lists Uplink, then Built in lists Downlink
   - Detail: description and pills, a "Your move" row with Open
   - "What it will use" with its words and no Decline
   - "Tools it can use" with Ask each time
   - Turn off, which hides it and keeps the data, and Uninstall
5. **app-support-card** (APP-47). The yearly support card in the sidebar, above Settings, on any page.
   - Support Freeorbit opens Settings, About, Support
   - Not now, I already gave
6. **app-support-rail** (APP-47). The folded sidebar: the card is its heart alone.
   - Clicking it is Support Freeorbit
7. **app-catalog-rail** (APP-25). The sidebar collapsed to its rail (APP-25.10, D-DS-181).
   - The app icon, then each place's icon in a square, Catalog framed as selected
   - The Expand button first in the status bar
   - The page takes the room the names gave up
8. **app-catalog-off** (APP-06). Plugin turned off.
   - The sidebar says none turned on
   - The row says turned off and the data is kept, with an Off pill
   - "Your data is kept" with Turn on, then "While it is off"
   - Delete data and Uninstall; deleting does not touch Gmail
9. **app-resume** (APP-11). Launch with two journeys paused (APP-11.4).
   - "Continue your move?" for Uplink, used last, with where it was left
   - Resume and Not now
   - Also paused: Downlink, with Resume this instead
   - A plugin that is off: Turn on and resume (APP-11.5)
   - One waiting on a new line: Review in the catalog
10. **app-confirm-uninstall** (APP-07). Dialog over the catalog. Keep my data (default) or Delete my data too. Cancel, or Uninstall.
11. **app-confirm-delete-data** (APP-08). Dialog over the catalog: what is deleted from this computer, and what is not.
   - The plugin supplies the lines; this frame shows Uplink's
   - The checklist, mail headers, Gmail itself, the new provider, backup files
   - Cancel, or Delete data
12. **app-catalog-tools** (APP-33). Chunk 25: `app-catalog` with the assistant on.
   - "Tools it can use": Search the web on Ask each time
   - Read a web page on Allow
   - Each says which tool it uses and where
13. **app-catalog-new-permission** (APP-05). After an update, the plugin is off until the user decides. The new line, then Accept and turn on, or Keep it off.
14. **app-not-found** (APP-10). An address with no plugin behind it.
   - A failed Placeholder: "No plugin called uplinks", and where to pick one
   - No Try again, since nothing can load (39c)

## First-run setup

<table>
<tr>
<td width="50%" valign="top"><a href="first-run-setup/app-setup-look.png"><img src="first-run-setup/app-setup-look.png" alt="app-setup-look" width="100%"></a><br><b>15. app-setup-look</b><br>APP-46, APP-22, APP-39</td>
<td width="50%" valign="top"><a href="first-run-setup/app-setup-look-breeze.png"><img src="first-run-setup/app-setup-look-breeze.png" alt="app-setup-look-breeze" width="100%"></a><br><b>16. app-setup-look-breeze</b><br>APP-46, APP-39</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="first-run-setup/app-setup-comfort.png"><img src="first-run-setup/app-setup-comfort.png" alt="app-setup-comfort" width="100%"></a><br><b>17. app-setup-comfort</b><br>APP-46, APP-26</td>
<td width="50%" valign="top"><a href="first-run-setup/app-setup-updates.png"><img src="first-run-setup/app-setup-updates.png" alt="app-setup-updates" width="100%"></a><br><b>18. app-setup-updates</b><br>APP-46, APP-20, APP-01</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="first-run-setup/app-setup-assistant.png"><img src="first-run-setup/app-setup-assistant.png" alt="app-setup-assistant" width="100%"></a><br><b>19. app-setup-assistant</b><br>APP-46, APP-02</td>
<td width="50%" valign="top"><a href="first-run-setup/app-setup-assistant-restart.png"><img src="first-run-setup/app-setup-assistant-restart.png" alt="app-setup-assistant-restart" width="100%"></a><br><b>20. app-setup-assistant-restart</b><br>APP-46</td>
</tr>
</table>

15. **app-setup-look** (APP-46, APP-22, APP-39). Setup, step 1 of 4, after the privacy promise, no shell.
   - Look cards, Theme, and Accent, as in Settings
   - Next; Skip setup keeps the defaults
16. **app-setup-look-breeze** (APP-46, APP-39). Step 1 with Breeze picked.
   - The page is already drawn in Breeze
   - So the choice shows as it is made
17. **app-setup-comfort** (APP-46, APP-26). Step 2: Text size, Density, Reduce motion, and the title bar, with Settings' own note.
   - Switched on, it says it shows from the next launch
   - Next, Back, Skip setup
18. **app-setup-updates** (APP-46, APP-20, APP-01). Step 3: Check when the app opens, off.
   - What a check sends, in plain words
   - Off, the app makes no connection of its own
19. **app-setup-assistant** (APP-46, APP-02). Step 4: the assistant is off, and where to turn it on.
   - No model or sign-in
   - Finish opens the catalog; Back, and no Skip setup
20. **app-setup-assistant-restart** (APP-46). Step 4 after choosing the system title bar.
   - Finish and restart, or Finish, restart later

## Settings

<table>
<tr>
<td width="50%" valign="top"><a href="settings/app-settings.png"><img src="settings/app-settings.png" alt="app-settings" width="100%"></a><br><b>21. app-settings</b><br>APP-45, APP-01, APP-11, APP-46</td>
<td width="50%" valign="top"><a href="settings/app-settings-appearance.png"><img src="settings/app-settings-appearance.png" alt="app-settings-appearance" width="100%"></a><br><b>22. app-settings-appearance</b><br>APP-22, APP-26, APP-39</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="settings/app-settings-solid.png"><img src="settings/app-settings-solid.png" alt="app-settings-solid" width="100%"></a><br><b>23. app-settings-solid</b><br>APP-26</td>
<td width="50%" valign="top"><a href="settings/app-settings-about.png"><img src="settings/app-settings-about.png" alt="app-settings-about" width="100%"></a><br><b>24. app-settings-about</b><br>APP-45, APP-19, APP-47</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="settings/app-settings-about-given.png"><img src="settings/app-settings-about-given.png" alt="app-settings-about-given" width="100%"></a><br><b>25. app-settings-about-given</b><br>APP-47</td>
<td width="50%" valign="top"><a href="settings/app-settings-custom.png"><img src="settings/app-settings-custom.png" alt="app-settings-custom" width="100%"></a><br><b>26. app-settings-custom</b><br>APP-26, APP-39</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="settings/app-settings-app-menu.png"><img src="settings/app-settings-app-menu.png" alt="app-settings-app-menu" width="100%"></a><br><b>27. app-settings-app-menu</b><br>APP-48</td>
<td width="50%" valign="top"><a href="settings/app-settings-app-menu-added.png"><img src="settings/app-settings-app-menu-added.png" alt="app-settings-app-menu-added" width="100%"></a><br><b>28. app-settings-app-menu-added</b><br>APP-48</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="settings/app-settings-app-menu-moved.png"><img src="settings/app-settings-app-menu-moved.png" alt="app-settings-app-menu-moved" width="100%"></a><br><b>29. app-settings-app-menu-moved</b><br>APP-48</td>
</tr>
</table>

21. **app-settings** (APP-45, APP-01, APP-11, APP-46). Settings opens on General (D-DS-177).
   - The six sections on the left, General picked
   - Privacy: Read again (APP-01); First-run setup: Run setup again (APP-46)
   - Opening the app: When a move is paused, Ask me (APP-11.6)
22. **app-settings-appearance** (APP-22, APP-26, APP-39). The Appearance section, in three groups, every row in view.
   - Look and colour: Look first, as cards with a picture each (APP-39)
   - Then Theme, the accent swatches, Scheme, Nebula, and Solid panels, off (APP-26.15)
   - Text and layout: Density, Font, Text size, Corners (APP-26)
   - Window and motion: Reduce motion, off (APP-26.14)
   - Then Use the system title bar, off (APP-39.14)
   - Each with its default selected, and Reset to defaults
23. **app-settings-solid** (APP-26). The Appearance section with Solid panels on, drawn in it (D-DS-213).
   - No sky: the page one plain colour
   - Sidebar, page head, and status bar a shade off the page, with no blur
   - Panels and groups opaque; every piece where it is with glass
24. **app-settings-about** (APP-45, APP-19, APP-47). The About section.
   - The licence, and freeorbit.org, Source code, Report a problem, each opening the browser
   - Support: the three links, Ask once a year on, I already gave (APP-47)
   - Advanced, with no settings yet (APP-19)
25. **app-settings-about-given** (APP-47). Support after I already gave.
   - A thank-you line, with Undo
26. **app-settings-custom** (APP-26, APP-39). The same page with other choices, drawn in them, so the effect of each shows.
   - The Breeze look, Sage, Compact, Large text, and Round corners
   - Solid panels stays off, its note saying Breeze has no glass (D-DS-214)
27. **app-settings-app-menu** (APP-48). General, run from an AppImage, not yet in the app menu.
   - App menu: Add to the app menu, under Opening the app
   - The note says what is written, and that nothing is until asked
28. **app-settings-app-menu-added** (APP-48). After Add.
   - In the app menu, done, with Remove
   - The note names the AppImage it starts, and to remove it before deleting
29. **app-settings-app-menu-moved** (APP-48). The AppImage moved since the entry was added.
   - Points at an old place, waiting, with Update and Remove
   - The note names the old place

## Assistant

<table>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-none.png"><img src="assistant/app-settings-ai-none.png" alt="app-settings-ai-none" width="100%"></a><br><b>30. app-settings-ai-none</b><br>APP-12, APP-13, APP-17</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-download.png"><img src="assistant/app-settings-ai-download.png" alt="app-settings-ai-download" width="100%"></a><br><b>31. app-settings-ai-download</b><br>APP-13</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-retry.png"><img src="assistant/app-settings-ai-retry.png" alt="app-settings-ai-retry" width="100%"></a><br><b>32. app-settings-ai-retry</b><br>APP-13</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-local.png"><img src="assistant/app-settings-ai-local.png" alt="app-settings-ai-local" width="100%"></a><br><b>33. app-settings-ai-local</b><br>APP-13, APP-17</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-ollama.png"><img src="assistant/app-settings-ai-ollama.png" alt="app-settings-ai-ollama" width="100%"></a><br><b>34. app-settings-ai-ollama</b><br>APP-12, APP-17</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-remote.png"><img src="assistant/app-settings-ai-remote.png" alt="app-settings-ai-remote" width="100%"></a><br><b>35. app-settings-ai-remote</b><br>APP-17</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-cloud-setup.png"><img src="assistant/app-settings-ai-cloud-setup.png" alt="app-settings-ai-cloud-setup" width="100%"></a><br><b>36. app-settings-ai-cloud-setup</b><br>APP-14</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-cloud.png"><img src="assistant/app-settings-ai-cloud.png" alt="app-settings-ai-cloud" width="100%"></a><br><b>37. app-settings-ai-cloud</b><br>APP-14</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-cloud-default.png"><img src="assistant/app-settings-ai-cloud-default.png" alt="app-settings-ai-cloud-default" width="100%"></a><br><b>38. app-settings-ai-cloud-default</b><br>APP-14, APP-17</td>
<td width="50%" valign="top"><a href="assistant/app-confirm-cloud.png"><img src="assistant/app-confirm-cloud.png" alt="app-confirm-cloud" width="100%"></a><br><b>39. app-confirm-cloud</b><br>APP-14</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-claude.png"><img src="assistant/app-settings-ai-claude.png" alt="app-settings-ai-claude" width="100%"></a><br><b>40. app-settings-ai-claude</b><br>APP-44</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-claude-setup.png"><img src="assistant/app-settings-ai-claude-setup.png" alt="app-settings-ai-claude-setup" width="100%"></a><br><b>41. app-settings-ai-claude-setup</b><br>APP-44</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-confirm-claude.png"><img src="assistant/app-confirm-claude.png" alt="app-confirm-claude" width="100%"></a><br><b>42. app-confirm-claude</b><br>APP-44, APP-14</td>
<td width="50%" valign="top"><a href="assistant/app-confirm-claude-refused.png"><img src="assistant/app-confirm-claude-refused.png" alt="app-confirm-claude-refused" width="100%"></a><br><b>43. app-confirm-claude-refused</b><br>APP-44</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-tool-empty.png"><img src="assistant/app-settings-tool-empty.png" alt="app-settings-tool-empty" width="100%"></a><br><b>44. app-settings-tool-empty</b><br>APP-32</td>
<td width="50%" valign="top"><a href="assistant/app-settings-tool.png"><img src="assistant/app-settings-tool.png" alt="app-settings-tool" width="100%"></a><br><b>45. app-settings-tool</b><br>APP-32</td>
</tr>
</table>

30. **app-settings-ai-none** (APP-12, APP-13, APP-17). Assistant on, and no model found.
   - Ollama is not answering at the address, with Check again
   - The Download row picks a size
   - It says the memory needed and where the files come from
31. **app-settings-ai-download** (APP-13). Assistant turned on, model download at 42% with Cancel. The status bar shows the download.
32. **app-settings-ai-retry** (APP-13). The Download row after a file failed its check (APP-13.10): Try again, the refusal in red, and both warnings, memory and disk, in its note. Drawn from the app (D-APP-062).
33. **app-settings-ai-local** (APP-13, APP-17). The downloaded model in the Model list, answering on this computer, with Remove.
34. **app-settings-ai-ollama** (APP-12, APP-17). Assistant on, with Ollama found on this computer.
   - The Model list shows its models
   - The choice is the default for every plugin
   - Check again, and the Ollama address marked Advanced
35. **app-settings-ai-remote** (APP-17). Ollama at another address. Where it runs says Another computer, and says what goes there.
36. **app-settings-ai-cloud-setup** (APP-14). The local assistant as it was, and a Cloud service group with the address, model, API key, and Connect. Other groups are left out, so the two show.
37. **app-settings-ai-cloud** (APP-14). Connected beside local. The local model is still in use, and the key is in the keychain, with Remove.
38. **app-settings-ai-cloud-default** (APP-14, APP-17). The cloud model chosen as the default. Where it runs says In the cloud, and says what goes there.
39. **app-confirm-cloud** (APP-14). Dialog over settings or the panel, when a model at an address is first chosen.
   - What is asked, and what a button adds, leaves for that address
   - Stay on this computer is the main action
40. **app-settings-ai-claude** (APP-44). Claude connected, between Assistant and Cloud service.
   - Where it runs is text, and the Model list includes Claude
   - One fixed model, and the key in the keychain, with Remove
   - Web tools run at Anthropic, for a plugin's buttons only
   - Spend by local month, part marked an estimate
   - The Claude console is the true bill
41. **app-settings-ai-claude-setup** (APP-44). Claude not connected: the API key field and Connect.
   - What the web tools do
   - Spend from before, kept after the key was removed
42. **app-confirm-claude** (APP-44, APP-14). Connect Claude: the confirmation with the key field.
   - What leaves the computer, and that Claude picks its pages
   - One test message; the cost is on the Claude account
   - Not now, and Connect Claude
43. **app-confirm-claude-refused** (APP-44). Connect Claude after Claude refused the key.
   - Claude's own words, with no part of the key
   - Nothing was saved; Try again
44. **app-settings-tool-empty** (APP-32). Advanced with nothing connected, and Connect, below the Claude and Cloud service groups.
45. **app-settings-tool** (APP-32). Chunk 25: Advanced with two tool servers connected, one on another computer.
   - Each has its address as plain text, its tool count, Check again, and Remove
   - A field to add another
   - Scrolled to the foot, under the Claude and Cloud service groups

## Data and updates

<table>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-backup.png"><img src="data-and-updates/app-backup.png" alt="app-backup" width="100%"></a><br><b>46. app-backup</b><br>APP-21</td>
<td width="50%" valign="top"><a href="data-and-updates/app-restore.png"><img src="data-and-updates/app-restore.png" alt="app-restore" width="100%"></a><br><b>47. app-restore</b><br>APP-21</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-restore-done.png"><img src="data-and-updates/app-restore-done.png" alt="app-restore-done" width="100%"></a><br><b>48. app-restore-done</b><br>APP-21</td>
<td width="50%" valign="top"><a href="data-and-updates/app-move-folder.png"><img src="data-and-updates/app-move-folder.png" alt="app-move-folder" width="100%"></a><br><b>49. app-move-folder</b><br>APP-18</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-use-folder.png"><img src="data-and-updates/app-use-folder.png" alt="app-use-folder" width="100%"></a><br><b>50. app-use-folder</b><br>APP-18</td>
<td width="50%" valign="top"><a href="data-and-updates/app-settings-sign-ins.png"><img src="data-and-updates/app-settings-sign-ins.png" alt="app-settings-sign-ins" width="100%"></a><br><b>51. app-settings-sign-ins</b><br>APP-49</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-confirm-sign-ins.png"><img src="data-and-updates/app-confirm-sign-ins.png" alt="app-confirm-sign-ins" width="100%"></a><br><b>52. app-confirm-sign-ins</b><br>APP-49</td>
<td width="50%" valign="top"><a href="data-and-updates/app-settings-sign-ins-none.png"><img src="data-and-updates/app-settings-sign-ins-none.png" alt="app-settings-sign-ins-none" width="100%"></a><br><b>53. app-settings-sign-ins-none</b><br>APP-49</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-settings-sign-ins-refused.png"><img src="data-and-updates/app-settings-sign-ins-refused.png" alt="app-settings-sign-ins-refused" width="100%"></a><br><b>54. app-settings-sign-ins-refused</b><br>APP-49</td>
<td width="50%" valign="top"><a href="data-and-updates/app-folder-missing.png"><img src="data-and-updates/app-folder-missing.png" alt="app-folder-missing" width="100%"></a><br><b>55. app-folder-missing</b><br>APP-18</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-launch-failed.png"><img src="data-and-updates/app-launch-failed.png" alt="app-launch-failed" width="100%"></a><br><b>56. app-launch-failed</b><br>APP-18</td>
<td width="50%" valign="top"><a href="data-and-updates/app-settings-update.png"><img src="data-and-updates/app-settings-update.png" alt="app-settings-update" width="100%"></a><br><b>57. app-settings-update</b><br>APP-20</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-confirm-update.png"><img src="data-and-updates/app-confirm-update.png" alt="app-confirm-update" width="100%"></a><br><b>58. app-confirm-update</b><br>APP-20</td>
</tr>
</table>

46. **app-backup** (APP-21). Dialog over settings. A passphrase entered twice, what the backup holds and leaves out, and that a lost passphrase cannot be recovered. Cancel, or Choose where to save.
47. **app-restore** (APP-21). Dialog over settings, also opened from first run. The picked file, its passphrase, and what it replaces. Cancel, or Restore. On a fresh install the replace warning is left out.
48. **app-restore-done** (APP-21). Dialog after the restart. The journey is back, and which accounts to reconnect.
49. **app-move-folder** (APP-18). Dialog over settings. From and to, then what happens: jobs pause, the app restarts, the old folder is deleted. Cancel, or Move.
50. **app-use-folder** (APP-18). Dialog over settings when the picked folder already holds Freeorbit data (APP-18.7): nothing is copied over it; Use this folder restarts on it. Drawn from the app (D-APP-062).
51. **app-settings-sign-ins** (APP-49). Settings, Data with a Sign-ins group.
   - Saved sign-ins: how many, and Remove all
   - The note says to remove them before uninstalling
52. **app-confirm-sign-ins** (APP-49). Remove all's confirm.
   - Each sign-in by name, and what stops working
   - What is kept
   - Remove sign-ins, as a danger button
53. **app-settings-sign-ins-none** (APP-49). Nothing saved.
   - None saved, and Remove all is off
54. **app-settings-sign-ins-refused** (APP-49). After Remove all, the keychain kept one.
   - 1 not removed, failed
   - The note names it, says what to do, and that the others went
55. **app-folder-missing** (APP-18). Full screen, no shell. The folder the app expected is not there. Try again, or Use another folder.
56. **app-launch-failed** (APP-18). Launch when the app cannot read its data, with no shell.
   - A failed Placeholder: what failed, the reason, and Try again (39c)
57. **app-settings-update** (APP-20). The Updates group with a version ready, what it changes, and Install.
58. **app-confirm-update** (APP-20). Dialog over settings, with a job running.
   - What pauses, the signature check, the restart, and a plugin needing an answer
   - "Running now" lists every running job's title, from any plugin
   - The app names no plugin itself
   - With nothing running, that line goes and the button says Install
   - Not now, or Pause and install

## Hand-over

<table>
<tr>
<td width="50%" valign="top"><a href="hand-over/app-handover.png"><img src="hand-over/app-handover.png" alt="app-handover" width="100%"></a><br><b>59. app-handover</b><br>APP-37, GM-33, DR-05</td>
<td width="50%" valign="top"><a href="hand-over/app-handover-sent.png"><img src="hand-over/app-handover-sent.png" alt="app-handover-sent" width="100%"></a><br><b>60. app-handover-sent</b><br>APP-37, GM-33</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="hand-over/app-handover-loading.png"><img src="hand-over/app-handover-loading.png" alt="app-handover-loading" width="100%"></a><br><b>61. app-handover-loading</b><br>APP-37</td>
</tr>
</table>

59. **app-handover** (APP-37, GM-33, DR-05). Dialog over Uplink's Accounts, with the Uplink and Downlink icons and an arrow.
   - Send services to Downlink: a copy of what is ticked, once
   - Neither plugin reads the other
   - Every service in a scrolling list: name, domains, checkbox, and a ticked count
   - Two skipped in Uplink are unticked; one the user added has no domain
   - Only what is shown goes, and nothing leaves the computer
   - Cancel and "Send 11 services"
60. **app-handover-sent** (APP-37, GM-33). Uplink's Accounts after a send.
   - Under the tabs: 11 services sent to Downlink on 4 Nov
   - Names and domains only; Downlink shows which were new
   - Open Downlink, and the checklist unchanged
61. **app-handover-loading** (APP-37). The hand-over dialog while its list loads.
   - A loading Placeholder in the dialog's body; Send waits (39c)

## Gallery

<table>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-buttons.png"><img src="gallery/app-gallery-buttons.png" alt="app-gallery-buttons" width="100%"></a><br><b>62. app-gallery-buttons</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-buttons-more.png"><img src="gallery/app-gallery-buttons-more.png" alt="app-gallery-buttons-more" width="100%"></a><br><b>63. app-gallery-buttons-more</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-button-sizes.png"><img src="gallery/app-gallery-button-sizes.png" alt="app-gallery-button-sizes" width="100%"></a><br><b>64. app-gallery-button-sizes</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-fields.png"><img src="gallery/app-gallery-fields.png" alt="app-gallery-fields" width="100%"></a><br><b>65. app-gallery-fields</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-search-and-rows.png"><img src="gallery/app-gallery-search-and-rows.png" alt="app-gallery-search-and-rows" width="100%"></a><br><b>66. app-gallery-search-and-rows</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-dates.png"><img src="gallery/app-gallery-dates.png" alt="app-gallery-dates" width="100%"></a><br><b>67. app-gallery-dates</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-calendar.png"><img src="gallery/app-gallery-calendar.png" alt="app-gallery-calendar" width="100%"></a><br><b>68. app-gallery-calendar</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-select.png"><img src="gallery/app-gallery-select.png" alt="app-gallery-select" width="100%"></a><br><b>69. app-gallery-select</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-select-open.png"><img src="gallery/app-gallery-select-open.png" alt="app-gallery-select-open" width="100%"></a><br><b>70. app-gallery-select-open</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-ticks.png"><img src="gallery/app-gallery-ticks.png" alt="app-gallery-ticks" width="100%"></a><br><b>71. app-gallery-ticks</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-cards.png"><img src="gallery/app-gallery-cards.png" alt="app-gallery-cards" width="100%"></a><br><b>72. app-gallery-cards</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-switch.png"><img src="gallery/app-gallery-switch.png" alt="app-gallery-switch" width="100%"></a><br><b>73. app-gallery-switch</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-status.png"><img src="gallery/app-gallery-status.png" alt="app-gallery-status" width="100%"></a><br><b>74. app-gallery-status</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-lines.png"><img src="gallery/app-gallery-lines.png" alt="app-gallery-lines" width="100%"></a><br><b>75. app-gallery-lines</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-placeholder.png"><img src="gallery/app-gallery-placeholder.png" alt="app-gallery-placeholder" width="100%"></a><br><b>76. app-gallery-placeholder</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-dialog.png"><img src="gallery/app-gallery-dialog.png" alt="app-gallery-dialog" width="100%"></a><br><b>77. app-gallery-dialog</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-steps.png"><img src="gallery/app-gallery-steps.png" alt="app-gallery-steps" width="100%"></a><br><b>78. app-gallery-steps</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-icons.png"><img src="gallery/app-gallery-icons.png" alt="app-gallery-icons" width="100%"></a><br><b>79. app-gallery-icons</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-links.png"><img src="gallery/app-gallery-links.png" alt="app-gallery-links" width="100%"></a><br><b>80. app-gallery-links</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-rows.png"><img src="gallery/app-gallery-rows.png" alt="app-gallery-rows" width="100%"></a><br><b>81. app-gallery-rows</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-groups.png"><img src="gallery/app-gallery-groups.png" alt="app-gallery-groups" width="100%"></a><br><b>82. app-gallery-groups</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-info-lists.png"><img src="gallery/app-gallery-info-lists.png" alt="app-gallery-info-lists" width="100%"></a><br><b>83. app-gallery-info-lists</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-release-notes.png"><img src="gallery/app-gallery-release-notes.png" alt="app-gallery-release-notes" width="100%"></a><br><b>84. app-gallery-release-notes</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-tables.png"><img src="gallery/app-gallery-tables.png" alt="app-gallery-tables" width="100%"></a><br><b>85. app-gallery-tables</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-guide.png"><img src="gallery/app-gallery-guide.png" alt="app-gallery-guide" width="100%"></a><br><b>86. app-gallery-guide</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-guide-tabs.png"><img src="gallery/app-gallery-guide-tabs.png" alt="app-gallery-guide-tabs" width="100%"></a><br><b>87. app-gallery-guide-tabs</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-overview.png"><img src="gallery/app-gallery-overview.png" alt="app-gallery-overview" width="100%"></a><br><b>88. app-gallery-overview</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-reply.png"><img src="gallery/app-gallery-reply.png" alt="app-gallery-reply" width="100%"></a><br><b>89. app-gallery-reply</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-boxes.png"><img src="gallery/app-gallery-boxes.png" alt="app-gallery-boxes" width="100%"></a><br><b>90. app-gallery-boxes</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-group-boxes.png"><img src="gallery/app-gallery-group-boxes.png" alt="app-gallery-group-boxes" width="100%"></a><br><b>91. app-gallery-group-boxes</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-headers.png"><img src="gallery/app-gallery-headers.png" alt="app-gallery-headers" width="100%"></a><br><b>92. app-gallery-headers</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-tabs.png"><img src="gallery/app-gallery-tabs.png" alt="app-gallery-tabs" width="100%"></a><br><b>93. app-gallery-tabs</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-part.png"><img src="gallery/app-gallery-part.png" alt="app-gallery-part" width="100%"></a><br><b>94. app-gallery-part</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-panes.png"><img src="gallery/app-gallery-panes.png" alt="app-gallery-panes" width="100%"></a><br><b>95. app-gallery-panes</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-frames.png"><img src="gallery/app-gallery-frames.png" alt="app-gallery-frames" width="100%"></a><br><b>96. app-gallery-frames</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-assistant.png"><img src="gallery/app-gallery-assistant.png" alt="app-gallery-assistant" width="100%"></a><br><b>97. app-gallery-assistant</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-assistant-proposal.png"><img src="gallery/app-gallery-assistant-proposal.png" alt="app-gallery-assistant-proposal" width="100%"></a><br><b>98. app-gallery-assistant-proposal</b><br>none</td>
<td width="50%" valign="top"><a href="gallery/app-gallery-assistant-parts.png"><img src="gallery/app-gallery-assistant-parts.png" alt="app-gallery-assistant-parts" width="100%"></a><br><b>99. app-gallery-assistant-parts</b><br>none</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="gallery/app-gallery-assistant-ask.png"><img src="gallery/app-gallery-assistant-ask.png" alt="app-gallery-assistant-ask" width="100%"></a><br><b>100. app-gallery-assistant-ask</b><br>none</td>
</tr>
</table>

62. **app-gallery-buttons** (none). Buttons, in every form and state.
63. **app-gallery-buttons-more** (none). Buttons, more forms, in every form and state.
64. **app-gallery-button-sizes** (none). Button sizes and rows, in every form and state.
65. **app-gallery-fields** (none). Fields, in every form and state.
66. **app-gallery-search-and-rows** (none). Search and form rows, in every form and state.
67. **app-gallery-dates** (none). Dates, in every form and state.
68. **app-gallery-calendar** (none). The calendar, in every form and state.
69. **app-gallery-select** (none). Select, in every form and state.
70. **app-gallery-select-open** (none). Select, open, in every form and state.
71. **app-gallery-ticks** (none). Tick boxes and radios, in every form and state.
72. **app-gallery-cards** (none). Cards and joined buttons, in every form and state.
73. **app-gallery-switch** (none). Switch and Menu, in every form and state.
74. **app-gallery-status** (none). Status, pills, and progress, in every form and state.
75. **app-gallery-lines** (none). Help and lines, in every form and state.
76. **app-gallery-placeholder** (none). Placeholder, in every form and state.
77. **app-gallery-dialog** (none). Confirm dialog, in every form and state.
78. **app-gallery-steps** (none). Numbered steps and consequence lists, in every form.
79. **app-gallery-icons** (none). Icons and small parts, in every form and state.
80. **app-gallery-links** (none). Links and tooltips, in every form and state.
81. **app-gallery-rows** (none). Selectable rows, in every form and state.
82. **app-gallery-groups** (none). List groups, in every form and state.
83. **app-gallery-info-lists** (none). Info lists, in every form and state.
84. **app-gallery-release-notes** (none). Release notes, short, scrolling, and with no markup.
85. **app-gallery-tables** (none). Tables, in every form and state.
86. **app-gallery-guide** (none). Guide, in every form and state.
87. **app-gallery-guide-tabs** (none). Guide tabs, in every form and state.
88. **app-gallery-overview** (none). Overview blocks, in every form and state.
89. **app-gallery-reply** (none). Reply, in every form and state.
90. **app-gallery-boxes** (none). Boxes, in every form and state.
91. **app-gallery-group-boxes** (none). Group boxes, in every form and state.
92. **app-gallery-headers** (none). Headers, in every form and state.
93. **app-gallery-tabs** (none). Page tabs, in every form and state.
94. **app-gallery-part** (none). Part page, in every form and state.
95. **app-gallery-panes** (none). Panes, in every form and state.
96. **app-gallery-frames** (none). Grids and feet, in every form and state.
97. **app-gallery-assistant** (none). Assistant: the conversation, in every form and state.
98. **app-gallery-assistant-proposal** (none). Assistant: a proposal, in every form and state.
99. **app-gallery-assistant-parts** (none). Assistant: the parts, in every form and state.
100. **app-gallery-assistant-ask** (none). Assistant: asking, in every form and state.
