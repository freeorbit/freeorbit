# App screens: storyboard

Written by `pnpm design:storyboard` from [the screen list](../../../app/design/screens.md). Do not edit it by hand. The frames are in the order a user meets them, two to a row. Open a picture for its full size, and read what it shows in the list under its grid.

Contents: [Catalog](#catalog) (8) · [Settings](#settings) (2) · [Assistant](#assistant) (11) · [Data and updates](#data-and-updates) (7) · [Hand-over](#hand-over) (2)

## Catalog

<table>
<tr>
<td width="50%" valign="top"><a href="catalog/app-privacy.png"><img src="catalog/app-privacy.png" alt="app-privacy" width="100%"></a><br><b>1. app-privacy</b><br>APP-01, APP-02, APP-21</td>
<td width="50%" valign="top"><a href="catalog/app-catalog-install.png"><img src="catalog/app-catalog-install.png" alt="app-catalog-install" width="100%"></a><br><b>2. app-catalog-install</b><br>APP-03, APP-04</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-catalog.png"><img src="catalog/app-catalog.png" alt="app-catalog" width="100%"></a><br><b>3. app-catalog</b><br>APP-09, APP-11</td>
<td width="50%" valign="top"><a href="catalog/app-catalog-off.png"><img src="catalog/app-catalog-off.png" alt="app-catalog-off" width="100%"></a><br><b>4. app-catalog-off</b><br>APP-06</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-confirm-uninstall.png"><img src="catalog/app-confirm-uninstall.png" alt="app-confirm-uninstall" width="100%"></a><br><b>5. app-confirm-uninstall</b><br>APP-07</td>
<td width="50%" valign="top"><a href="catalog/app-confirm-delete-data.png"><img src="catalog/app-confirm-delete-data.png" alt="app-confirm-delete-data" width="100%"></a><br><b>6. app-confirm-delete-data</b><br>APP-08</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="catalog/app-catalog-tools.png"><img src="catalog/app-catalog-tools.png" alt="app-catalog-tools" width="100%"></a><br><b>7. app-catalog-tools</b><br>APP-33</td>
<td width="50%" valign="top"><a href="catalog/app-catalog-new-permission.png"><img src="catalog/app-catalog-new-permission.png" alt="app-catalog-new-permission" width="100%"></a><br><b>8. app-catalog-new-permission</b><br>APP-05</td>
</tr>
</table>

1. **app-privacy** (APP-01, APP-02, APP-21). First run, one full screen, no shell. Four promises, then "Continue to the catalog", and a "Restore from a backup" link. The same promise opens again from Settings. No model prompt.
2. **app-catalog-install** (APP-03, APP-04). Catalog with nothing installed. Built in lists Uplink, selected, and Downlink, each "Not installed", then Coming later. The detail gives the description, the Built in, version, and Works without AI pills, and "What it will use": each line with what it reaches, a Decline button, and its word (Read-only, Can change, When you enter it, Local, Optional). Install, Not now, and that installing does not turn the assistant on.
3. **app-catalog** (APP-09, APP-11). Catalog with Uplink installed. Installed lists Uplink, then Built in lists Downlink. The detail gives the description and pills, a "Your move" row with Open, "What it will use" with its words and no Decline, and "Tools it can use" with Ask each time. Turn off, a line that it hides the plugin and keeps the data, and Uninstall.
4. **app-catalog-off** (APP-06). Plugin turned off. The sidebar says none turned on. The row says turned off and that the data is kept, with an Off pill. "Your data is kept" with Turn on, then "While it is off": reads a Takeout archive, shows in the sidebar, and saved on this computer, kept. Delete data and Uninstall, with a line that deleting does not touch Gmail.
5. **app-confirm-uninstall** (APP-07). Dialog over the catalog. Keep my data (default) or Delete my data too. Cancel, or Uninstall.
6. **app-confirm-delete-data** (APP-08). Dialog over the catalog. What is deleted from this computer and what is not. The plugin supplies the lines. This frame shows Uplink's: the checklist, mail headers, Gmail itself, the new provider, and backup files. Cancel, or Delete data.
7. **app-catalog-tools** (APP-33). Chunk 25. `app-catalog` with the assistant on. "Tools it can use": Search the web on Ask each time and Read a web page on Allow, each saying which tool it uses and where.
8. **app-catalog-new-permission** (APP-05). After an update, the plugin is off until the user decides. The new line, then Accept and turn on, or Keep it off.

## Settings

<table>
<tr>
<td width="50%" valign="top"><a href="settings/app-settings.png"><img src="settings/app-settings.png" alt="app-settings" width="100%"></a><br><b>9. app-settings</b><br>APP-12, APP-17, APP-18, APP-19, APP-20, APP-21, APP-22, APP-26</td>
<td width="50%" valign="top"><a href="settings/app-settings-custom.png"><img src="settings/app-settings-custom.png" alt="app-settings-custom" width="100%"></a><br><b>10. app-settings-custom</b><br>APP-26</td>
</tr>
</table>

9. **app-settings** (APP-12, APP-17, APP-18, APP-19, APP-20, APP-21, APP-22, APP-26). One centered column of group boxes in the System Settings form layout: Privacy, Storage and backup, Updates, Appearance, Assistant (off), and Advanced. Appearance holds Theme (Light, Dark), the accent swatches named beside them, then APP-26: Scheme (Breeze, Sage), Density (Comfortable, Compact), Font (Noto Sans, System font), Text size (Small, Normal, Large), and Corners (Square, Breeze, Round), each a segmented button with the default selected, and Reset to defaults. Advanced says there are no advanced settings yet. Drawn for chunk 21.
10. **app-settings-custom** (APP-26). The same page with Sage, Compact, Large text, and Round corners chosen, drawn in them, so the effect of each choice shows.

## Assistant

<table>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-none.png"><img src="assistant/app-settings-ai-none.png" alt="app-settings-ai-none" width="100%"></a><br><b>11. app-settings-ai-none</b><br>APP-12, APP-13, APP-17</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-download.png"><img src="assistant/app-settings-ai-download.png" alt="app-settings-ai-download" width="100%"></a><br><b>12. app-settings-ai-download</b><br>APP-13</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-local.png"><img src="assistant/app-settings-ai-local.png" alt="app-settings-ai-local" width="100%"></a><br><b>13. app-settings-ai-local</b><br>APP-13, APP-17</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-ollama.png"><img src="assistant/app-settings-ai-ollama.png" alt="app-settings-ai-ollama" width="100%"></a><br><b>14. app-settings-ai-ollama</b><br>APP-12, APP-17</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-remote.png"><img src="assistant/app-settings-ai-remote.png" alt="app-settings-ai-remote" width="100%"></a><br><b>15. app-settings-ai-remote</b><br>APP-17</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-cloud-setup.png"><img src="assistant/app-settings-ai-cloud-setup.png" alt="app-settings-ai-cloud-setup" width="100%"></a><br><b>16. app-settings-ai-cloud-setup</b><br>APP-14</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-cloud.png"><img src="assistant/app-settings-ai-cloud.png" alt="app-settings-ai-cloud" width="100%"></a><br><b>17. app-settings-ai-cloud</b><br>APP-14</td>
<td width="50%" valign="top"><a href="assistant/app-settings-ai-cloud-default.png"><img src="assistant/app-settings-ai-cloud-default.png" alt="app-settings-ai-cloud-default" width="100%"></a><br><b>18. app-settings-ai-cloud-default</b><br>APP-14, APP-17</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-confirm-cloud.png"><img src="assistant/app-confirm-cloud.png" alt="app-confirm-cloud" width="100%"></a><br><b>19. app-confirm-cloud</b><br>APP-14</td>
<td width="50%" valign="top"><a href="assistant/app-settings-tool-empty.png"><img src="assistant/app-settings-tool-empty.png" alt="app-settings-tool-empty" width="100%"></a><br><b>20. app-settings-tool-empty</b><br>APP-32</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/app-settings-tool.png"><img src="assistant/app-settings-tool.png" alt="app-settings-tool" width="100%"></a><br><b>21. app-settings-tool</b><br>APP-32</td>
</tr>
</table>

11. **app-settings-ai-none** (APP-12, APP-13, APP-17). Assistant on, and no model found. Says Ollama is not answering at the address, with Check again. The Download row picks a size, and says the memory it needs and where the files come from.
12. **app-settings-ai-download** (APP-13). Assistant turned on, model download at 42% with Cancel. The status bar shows the download.
13. **app-settings-ai-local** (APP-13, APP-17). The downloaded model in the Model list, answering on this computer, with Remove.
14. **app-settings-ai-ollama** (APP-12, APP-17). Assistant on, with Ollama found on this computer. The Model list shows its models, and the choice is the default for every plugin. Check again, and the Ollama address marked Advanced.
15. **app-settings-ai-remote** (APP-17). Ollama at another address. Where it runs says Another computer, and says what goes there.
16. **app-settings-ai-cloud-setup** (APP-14). The local assistant as it was, and a Cloud service group with the address, model, API key, and Connect. Other groups are left out, so the two show.
17. **app-settings-ai-cloud** (APP-14). Connected beside local. The local model is still in use, and the key is in the keychain, with Remove.
18. **app-settings-ai-cloud-default** (APP-14, APP-17). The cloud model chosen as the default. Where it runs says In the cloud, and says what goes there.
19. **app-confirm-cloud** (APP-14). Dialog over settings or the panel, the first time a model at an address is chosen. What is asked, and what a button adds, leaves this computer for that address. Stay on this computer is the main action.
20. **app-settings-tool-empty** (APP-32). Advanced with nothing connected, and Connect.
21. **app-settings-tool** (APP-32). Chunk 25. Advanced with two tool servers connected, one on another computer, and a field to add another. Each has its address, how many tools it has, Check again, and Remove. Other groups are left out, so the group shows.

## Data and updates

<table>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-backup.png"><img src="data-and-updates/app-backup.png" alt="app-backup" width="100%"></a><br><b>22. app-backup</b><br>APP-21</td>
<td width="50%" valign="top"><a href="data-and-updates/app-restore.png"><img src="data-and-updates/app-restore.png" alt="app-restore" width="100%"></a><br><b>23. app-restore</b><br>APP-21</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-restore-done.png"><img src="data-and-updates/app-restore-done.png" alt="app-restore-done" width="100%"></a><br><b>24. app-restore-done</b><br>APP-21</td>
<td width="50%" valign="top"><a href="data-and-updates/app-move-folder.png"><img src="data-and-updates/app-move-folder.png" alt="app-move-folder" width="100%"></a><br><b>25. app-move-folder</b><br>APP-18</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-folder-missing.png"><img src="data-and-updates/app-folder-missing.png" alt="app-folder-missing" width="100%"></a><br><b>26. app-folder-missing</b><br>APP-18</td>
<td width="50%" valign="top"><a href="data-and-updates/app-settings-update.png"><img src="data-and-updates/app-settings-update.png" alt="app-settings-update" width="100%"></a><br><b>27. app-settings-update</b><br>APP-20</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="data-and-updates/app-confirm-update.png"><img src="data-and-updates/app-confirm-update.png" alt="app-confirm-update" width="100%"></a><br><b>28. app-confirm-update</b><br>APP-20</td>
</tr>
</table>

22. **app-backup** (APP-21). Dialog over settings. A passphrase entered twice, what the backup holds and leaves out, and that a lost passphrase cannot be recovered. Cancel, or Choose where to save.
23. **app-restore** (APP-21). Dialog over settings, also opened from first run. The picked file, its passphrase, and what it replaces. Cancel, or Restore. On a fresh install the replace warning is left out.
24. **app-restore-done** (APP-21). Dialog after the restart. The journey is back, and which accounts to reconnect.
25. **app-move-folder** (APP-18). Dialog over settings. From and to, then what happens: jobs pause, the app restarts, the old folder is deleted. Cancel, or Move.
26. **app-folder-missing** (APP-18). Full screen, no shell. The folder the app expected is not there. Try again, or Use another folder.
27. **app-settings-update** (APP-20). The Updates group with a version ready, what it changes, and Install.
28. **app-confirm-update** (APP-20). Dialog over settings, with a job running. What pauses, the signature check, the restart, and a plugin that needs an answer. "Running now" lists the title of every running job, from any plugin, and the app names no plugin itself. With nothing running, that sentence is left out and the main button says Install. Not now, or Pause and install.

## Hand-over

<table>
<tr>
<td width="50%" valign="top"><a href="hand-over/app-handover.png"><img src="hand-over/app-handover.png" alt="app-handover" width="100%"></a><br><b>29. app-handover</b><br>APP-37, GM-33, DR-05</td>
<td width="50%" valign="top"><a href="hand-over/app-handover-sent.png"><img src="hand-over/app-handover-sent.png" alt="app-handover-sent" width="100%"></a><br><b>30. app-handover-sent</b><br>APP-37, GM-33</td>
</tr>
</table>

29. **app-handover** (APP-37, GM-33, DR-05). Dialog over Uplink's Accounts. The Uplink and Downlink icons with an arrow. Send services to Downlink: a copy of what is ticked, once, and neither plugin reads the other. Every service in a scrolling list, with its name and domains and a checkbox, and a count of the ticked ones. Two skipped in Uplink are unticked, and one the user added has no domain. A line says only what is shown goes, nothing else Uplink keeps is sent, and nothing leaves the computer. Cancel and "Send 11 services".
30. **app-handover-sent** (APP-37, GM-33). Uplink's Accounts after a send. Under the tabs, a line says 11 services were sent to Downlink on 4 Nov, names and domains only, and that Downlink shows which were new, with Open Downlink. The checklist is unchanged.
