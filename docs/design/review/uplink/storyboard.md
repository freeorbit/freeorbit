# Uplink screens: storyboard

Written by `pnpm design:storyboard` from [the screen list](../../../plugins/uplink/design/screens.md). Do not edit it by hand. The frames are in the order a user meets them, two to a row. Open a picture for its full size, and read what it shows in the list under its grid.

Contents: [Overview](#overview) (4) · [Prepare](#prepare) (7) · [Move](#move) (14) · [Accounts](#accounts) (18) · [Finish](#finish) (8) · [Assistant](#assistant) (14)

## Overview

<table>
<tr>
<td width="50%" valign="top"><a href="overview/gm-overview.png"><img src="overview/gm-overview.png" alt="gm-overview" width="100%"></a><br><b>1. gm-overview</b><br>APP-10, GM-01</td>
<td width="50%" valign="top"><a href="overview/gm-overview-running.png"><img src="overview/gm-overview-running.png" alt="gm-overview-running" width="100%"></a><br><b>2. gm-overview-running</b><br>GM-07, GM-13</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="overview/gm-overview-waiting.png"><img src="overview/gm-overview-waiting.png" alt="gm-overview-waiting" width="100%"></a><br><b>3. gm-overview-waiting</b><br>GM-07, GM-11, GM-18</td>
<td width="50%" valign="top"><a href="overview/gm-overview-guided.png"><img src="overview/gm-overview-guided.png" alt="gm-overview-guided" width="100%"></a><br><b>4. gm-overview-guided</b><br>GM-07, GM-08, GM-09, GM-10</td>
</tr>
</table>

1. **gm-overview** (APP-10, GM-01). Nothing started. Prepare is the suggested next part. Its first step is Bring in your Takeout. Accounts says it needs a Takeout archive. Move, Accounts, and Finish each say what they need and link to it, and can still be opened. "About this plugin" sits under the header.
2. **gm-overview-running** (GM-07, GM-13). Chunk 14b, for Fastmail. Prepare done: the Takeout was read, read-only. Mail copying at 62%. The job shows on the Move block, in the summary strip, and in the shell Activity box. Accounts is the suggested next part, because the scan can run while mail copies. "About this plugin" sits under the header.
3. **gm-overview-waiting** (GM-07, GM-11, GM-18). Chunk 14b, for Fastmail. Prepare done, the same Takeout line. Move is waiting on the user (the forwarding code) and has a failed folder. Move is the suggested next part. Accounts shows 90 of 142 services handled. "About this plugin" sits under the header.
4. **gm-overview-guided** (GM-07, GM-08, GM-09, GM-10). Chunk 14, for Proton. Prepare done. Nothing runs, because Proton does the import. Move is waiting on you and is the suggested next part: the mail file is saved and waits on the import, contacts are imported, the calendar is not started, and the check comes after an import. "Open Mail" is the accent button. Accounts shows 90 of 142 services handled.

## Prepare

<table>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare.png"><img src="prepare/gm-prepare.png" alt="gm-prepare" width="100%"></a><br><b>5. gm-prepare</b><br>GM-01, GM-02, GM-03, GM-04</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-setup.png"><img src="prepare/gm-prepare-setup.png" alt="gm-prepare-setup" width="100%"></a><br><b>6. gm-prepare-setup</b><br>GM-06, APP-23</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-setup-refused.png"><img src="prepare/gm-prepare-setup-refused.png" alt="gm-prepare-setup-refused" width="100%"></a><br><b>7. gm-prepare-setup-refused</b><br>GM-06</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-own-domain.png"><img src="prepare/gm-prepare-own-domain.png" alt="gm-prepare-own-domain" width="100%"></a><br><b>8. gm-prepare-own-domain</b><br>GM-24</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-imap.png"><img src="prepare/gm-prepare-imap.png" alt="gm-prepare-imap" width="100%"></a><br><b>9. gm-prepare-imap</b><br>GM-26, GM-01</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-imap-refused.png"><img src="prepare/gm-prepare-imap-refused.png" alt="gm-prepare-imap-refused" width="100%"></a><br><b>10. gm-prepare-imap-refused</b><br>GM-26</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-imap-connected.png"><img src="prepare/gm-prepare-imap-connected.png" alt="gm-prepare-imap-connected" width="100%"></a><br><b>11. gm-prepare-imap-connected</b><br>GM-26, GM-02</td>
</tr>
</table>

5. **gm-prepare** (GM-01, GM-02, GM-03, GM-04). Choose a provider open. One row per provider: a radio, the name, what it is often chosen for, then privacy, price, own domain, encryption, and storage. Nothing is scored or sorted for the user. The list scrolls, so a provider added later is another row. Proton Mail is selected, and nothing is saved until "Use Proton Mail". Bring in your Takeout is done and read-only, and offers Forget this archive. Size of the job says the counts are a snapshot. "About choosing a provider" sits at the top of the pane.
6. **gm-prepare-setup** (GM-06, APP-23). Set up the new account open, for Proton Mail, with "For Proton Mail" on the right of the title. The step list shows the step as "Waiting on you". "About setting up the new account" says what the user does on Proton's site, what this app cannot do (create the account, pay, pass identity checks), when to come back, and that they can leave and pick up here later. Three numbered steps: open the signup page (a quiet outbound button), pick an address and a plan and create the account (Proton may ask to pay or confirm identity), and enter the new address. The field sits in step 3 with "name@proton.me" as its placeholder and "Use this address" dimmed beside it. "After this step" at the bottom of the pane says Move copies to this address and forwards new Gmail to it, and nothing is sent until those steps start. Nothing is saved, so leaving and opening this step again is the pause and the resume. Not drawn: after the address is used, the step note shows it, step 3 shows it with Change, and after a re-pick a line says which provider it was entered under. The user opens Move when they want.
7. **gm-prepare-setup-refused** (GM-06). The same step as `gm-prepare-setup`. The field holds `you@` with a stronger border. A line under it, with a small "!" badge, says it is not a full address and needs a name, an @, and a domain, such as name@proton.me. "Use this address" stays dimmed. The danger color is not used, because nothing is deleted.
8. **gm-prepare-own-domain** (GM-24). The same step. Step 2 holds a bordered "Using your own domain" note with an "Advanced" pill: add the domain in Proton's settings and change its DNS at the registrar, and this app does not do either. The field holds `tomas@okafor.example.org`, its hint adds "or one on your own domain", and "Use this address" is the accent button. An own-domain address with advanced mode off is not drawn.
9. **gm-prepare-imap** (GM-26, GM-01). Chunk 18. Prepare, whose first step always offers both, the IMAP box with the Advanced tag. The first step is "Bring in your mail", with two group boxes: "From a Takeout archive" (Choose the archive, Open Google Takeout) and "Or connect to Gmail with IMAP" with an Advanced tag, a line that it is mail only, the Gmail address, an empty app-password field, Make an app password at Google, and a box that names `imap.gmail.com`, says read-only and the keychain, with Allow and connect. The page scrolls when the window is short.
10. **gm-prepare-imap-refused** (GM-26). The same after Gmail refused the password. The field has the stronger border, and a "!" line says to use an app password made for this app, with the 16-letter shape, not the Google password. Allow and connect is dimmed until the field changes. Not the danger color.
11. **gm-prepare-imap-connected** (GM-26, GM-02). Connected. The step note and the pill say connected and read-only. A "Gmail over IMAP" group box with the account and server, the folders and their live counts, Count again, and Disconnect, which forgets the app password and keeps what was scanned or copied. The size step reads "live". "After this step" says the size, the scan, and the mail copy read from IMAP, and contacts and calendars need a Takeout or a skip. The aside names the connection with Disconnect.

## Move

<table>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-imap-contacts.png"><img src="move/gm-move-imap-contacts.png" alt="gm-move-imap-contacts" width="100%"></a><br><b>12. gm-move-imap-contacts</b><br>GM-26, GM-08</td>
<td width="50%" valign="top"><a href="move/gm-move.png"><img src="move/gm-move.png" alt="gm-move" width="100%"></a><br><b>13. gm-move</b><br>GM-07, GM-08, GM-09</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-forward.png"><img src="move/gm-move-forward.png" alt="gm-move-forward" width="100%"></a><br><b>14. gm-move-forward</b><br>GM-11</td>
<td width="50%" valign="top"><a href="move/gm-move-forward-on.png"><img src="move/gm-move-forward-on.png" alt="gm-move-forward-on" width="100%"></a><br><b>15. gm-move-forward-on</b><br>GM-11</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-filters.png"><img src="move/gm-move-filters.png" alt="gm-move-filters" width="100%"></a><br><b>16. gm-move-filters</b><br>GM-12</td>
<td width="50%" valign="top"><a href="move/gm-move-filters-none.png"><img src="move/gm-move-filters-none.png" alt="gm-move-filters-none" width="100%"></a><br><b>17. gm-move-filters-none</b><br>GM-12</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-connect.png"><img src="move/gm-move-connect.png" alt="gm-move-connect" width="100%"></a><br><b>18. gm-move-connect</b><br>GM-07</td>
<td width="50%" valign="top"><a href="move/gm-move-connect-refused.png"><img src="move/gm-move-connect-refused.png" alt="gm-move-connect-refused" width="100%"></a><br><b>19. gm-move-connect-refused</b><br>GM-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-imap-ready.png"><img src="move/gm-move-imap-ready.png" alt="gm-move-imap-ready" width="100%"></a><br><b>20. gm-move-imap-ready</b><br>GM-07</td>
<td width="50%" valign="top"><a href="move/gm-move-check-imap.png"><img src="move/gm-move-check-imap.png" alt="gm-move-check-imap" width="100%"></a><br><b>21. gm-move-check-imap</b><br>GM-10</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-guided.png"><img src="move/gm-move-guided.png" alt="gm-move-guided" width="100%"></a><br><b>22. gm-move-guided</b><br>GM-07</td>
<td width="50%" valign="top"><a href="move/gm-move-contacts.png"><img src="move/gm-move-contacts.png" alt="gm-move-contacts" width="100%"></a><br><b>23. gm-move-contacts</b><br>GM-08</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-calendar.png"><img src="move/gm-move-calendar.png" alt="gm-move-calendar" width="100%"></a><br><b>24. gm-move-calendar</b><br>GM-09</td>
<td width="50%" valign="top"><a href="move/gm-move-check.png"><img src="move/gm-move-check.png" alt="gm-move-check" width="100%"></a><br><b>25. gm-move-check</b><br>GM-10</td>
</tr>
</table>

12. **gm-move-imap-contacts** (GM-26, GM-08). Move with Gmail over IMAP and no archive. Mail is ready from Gmail over IMAP. Contacts is open: IMAP carries mail only, so contacts need a Takeout archive, with Bring in a Takeout on Prepare and Skip contacts. Calendar says the same in the step list.
13. **gm-move** (GM-07, GM-08, GM-09). Chunk 14b. The IMAP copy, to mara.lindqvist@newmail.example.net. Mail open, copying. Folder rows show copied, copying, failed with Retry, and excluded with Include. Pause. The other steps sit in the list with their status. "About copying mail" sits at the top of the pane, and the line under the title is the folder count.
14. **gm-move-forward** (GM-11). Chunk 15, Proton. Forward new mail, waiting on the confirmation. "About forwarding new mail" says the user turns it on in Gmail, the app does not change Gmail, and Google sends a confirmation to the new address first. Step 1 (add the address in Gmail's Forwarding and POP/IMAP settings, with an outbound button) is done. Step 2 says Google's mail can take a few minutes and may land in Spam, with "I confirmed it". Step 3 is greyed until then.
15. **gm-move-forward-on** (GM-11). Forwarding recorded on. The pill says "On in Gmail", and "Steps to turn it off" sits on the right. Steps 1 and 2 done. Step 3 says what to turn on in Gmail, with the outbound settings button. A bordered box asks "Which did you pick in Gmail?", says this app does not change Gmail and only remembers what was set there, and offers "I kept a copy in Gmail" (picked, the default) and "I chose not to keep a copy", each naming Gmail's option. A line repeats what the user said. A box says new Gmail reaches the new address and Finish uses it. Not drawn: the turn-off steps.
16. **gm-move-filters** (GM-12). Filters and labels. The help says nothing is recreated, and what the two marks mean. Filters from the archive, each with its criteria, what it does, and a "Recreate myself" or "Ignore" mark. A filter that forwards says to check it still makes sense. Labels with their message counts and the same marks. Each list shows the first rows and "Show all".
17. **gm-move-filters-none** (GM-12). The same, when the archive has no filters file. A box says to read them in Gmail's Filters and Blocked Addresses settings, with an outbound button. Labels are still listed from the mail.
18. **gm-move-connect** (GM-07). Chunk 14b, Fastmail. Mail before connecting. "About copying mail to Fastmail" says the app signs in and copies, Fastmail wants an app password, the password is kept in the keychain, and Gmail is not changed. Server (pre-filled `imap.fastmail.com`), sign in as, and app password, with an outbound "Make an app password at Fastmail". A bordered approval box names the server and the manifest reason, says the app connects to no other server for this and asks again if the server changes, and has "Allow and connect".
19. **gm-move-connect-refused** (GM-07). The same, after Fastmail refused the password. The field has the stronger border, and a "!" line says to use an app password made for this app. "Allow and connect" is dimmed until the password changes.
20. **gm-move-imap-ready** (GM-07). Connected, before copying. "Connected as mara.lindqvist@newmail.example.net · Change" on the right. Folders to copy with a checkbox, the message count, and where each goes: Inbox, Fastmail's own Sent, Archive, or a new folder. Spam is left out. A line says an existing folder gets the mail added and nothing there is deleted. A box gives the number of copies and the time estimate. "Start copying".
21. **gm-move-check-imap** (GM-10). The check read over IMAP, with "Count again". One row per copied folder, archive count against Fastmail's, then contacts with a typed count and the calendar skipped. Archived is 1 fewer. Its box says Fastmail turned one away as too large, with "Retry the folder" and "Accept and continue".
22. **gm-move-guided** (GM-07). Chunk 14. Mail for Proton, before the import. "About bringing mail to Proton" says the app cannot write to Proton, saves one file for Proton's own import, and does not change Gmail. The folders in the archive have a checkbox, the message count, and Included or Left out. Spam is left out. A line says a message with more than one folder stays in the file if any of them is ticked. Three steps: save the mail file (the count), open Proton's import page (outbound), and "I imported it", dimmed until the file is saved.
23. **gm-move-contacts** (GM-08). Chunk 14. Contacts, the file saved. "Skip contacts" on the right of the title. The count. Step 1 shows the saved file, its folder, and the count, with Save again. Open Proton's contacts (outbound). "I imported them" is the accent button. A line says a failed import is retried by saving and importing again, and contacts already in Proton stay.
24. **gm-move-calendar** (GM-09). Chunk 14. Calendar, before saving. "Skip calendars" on the right. Three calendars with a checkbox and an event count, and one left out. Save 2 calendars as iCal files, open Proton's calendar (outbound), and "I imported them", dimmed.
25. **gm-move-check** (GM-10). Chunk 14. Check the copy. A table: what, saved from Gmail, in Proton, result. Mail and contacts have a count the user typed, because the app cannot read Proton. Mail is 88 fewer, contacts are the same, and the calendar was skipped. A box for the mail difference has "Back to Mail" and "Accept and continue". The help says what is counted on each side and why counts can differ.

## Accounts

<table>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts.png"><img src="accounts/gm-accounts.png" alt="gm-accounts" width="100%"></a><br><b>26. gm-accounts</b><br>GM-34, GM-14, GM-15, GM-16, GM-17, GM-18, GM-31, APP-24</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-source-hover.png"><img src="accounts/gm-accounts-source-hover.png" alt="gm-accounts-source-hover" width="100%"></a><br><b>27. gm-accounts-source-hover</b><br>GM-16, APP-24</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell.png"><img src="accounts/gm-accounts-tell.png" alt="gm-accounts-tell" width="100%"></a><br><b>28. gm-accounts-tell</b><br>GM-19, GM-20</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-confirm.png"><img src="accounts/gm-accounts-tell-confirm.png" alt="gm-accounts-tell-confirm" width="100%"></a><br><b>29. gm-accounts-tell-confirm</b><br>GM-20</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-sent.png"><img src="accounts/gm-accounts-tell-sent.png" alt="gm-accounts-tell-sent" width="100%"></a><br><b>30. gm-accounts-tell-sent</b><br>GM-20</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-guided.png"><img src="accounts/gm-accounts-tell-guided.png" alt="gm-accounts-tell-guided" width="100%"></a><br><b>31. gm-accounts-tell-guided</b><br>GM-19, GM-20</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-added.png"><img src="accounts/gm-accounts-added.png" alt="gm-accounts-added" width="100%"></a><br><b>32. gm-accounts-added</b><br>GM-17, GM-18, GM-27, GM-32</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-send.png"><img src="accounts/gm-accounts-send.png" alt="gm-accounts-send" width="100%"></a><br><b>33. gm-accounts-send</b><br>GM-33</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-confirm-remove-service.png"><img src="accounts/gm-confirm-remove-service.png" alt="gm-confirm-remove-service" width="100%"></a><br><b>34. gm-confirm-remove-service</b><br>GM-32</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-no-guide.png"><img src="accounts/gm-accounts-no-guide.png" alt="gm-accounts-no-guide" width="100%"></a><br><b>35. gm-accounts-no-guide</b><br>GM-16, GM-17, GM-31, GM-32</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-task-gap.png"><img src="accounts/gm-accounts-task-gap.png" alt="gm-accounts-task-gap" width="100%"></a><br><b>36. gm-accounts-task-gap</b><br>GM-16, GM-31, GM-34</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-other-emails.png"><img src="accounts/gm-accounts-other-emails.png" alt="gm-accounts-other-emails" width="100%"></a><br><b>37. gm-accounts-other-emails</b><br>GM-16, GM-34</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-unsubscribe.png"><img src="accounts/gm-accounts-unsubscribe.png" alt="gm-accounts-unsubscribe" width="100%"></a><br><b>38. gm-accounts-unsubscribe</b><br>GM-15, GM-16, GM-34</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-help-hidden.png"><img src="accounts/gm-accounts-help-hidden.png" alt="gm-accounts-help-hidden" width="100%"></a><br><b>39. gm-accounts-help-hidden</b><br>GM-13, GM-14, GM-16, APP-24</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-own-guide.png"><img src="accounts/gm-accounts-own-guide.png" alt="gm-accounts-own-guide" width="100%"></a><br><b>40. gm-accounts-own-guide</b><br>GM-16, GM-31, APP-24</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-edit-guide.png"><img src="accounts/gm-accounts-edit-guide.png" alt="gm-accounts-edit-guide" width="100%"></a><br><b>41. gm-accounts-edit-guide</b><br>GM-31, APP-24</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-reorder.png"><img src="accounts/gm-accounts-reorder.png" alt="gm-accounts-reorder" width="100%"></a><br><b>42. gm-accounts-reorder</b><br>GM-14, GM-15</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-scan.png"><img src="accounts/gm-accounts-scan.png" alt="gm-accounts-scan" width="100%"></a><br><b>43. gm-accounts-scan</b><br>GM-13</td>
</tr>
</table>

26. **gm-accounts** (GM-34, GM-14, GM-15, GM-16, GM-17, GM-18, GM-31, APP-24). The checklist. "About the checklist" sits under the tabs, with Hide. Counts per status, filters, Suggested order with a Reorder button that opens `gm-accounts-reorder`, and groups by category. "Change category ▾" opens the category menu. Chase is open. "Why it is on your list" shows the message count, the years, the kinds, and the domains, with the addresses behind "+2". The guide is one bordered accordion. Where to change it is open, with Contact info and Security settings link buttons. Steps is open, with number badges. "If the code does not arrive" is collapsed and shows "2 steps". Edit guide is on the right of the header. Riverside Climbing has no guide yet. Each category group is a bordered box with lines between rows. Its name sits above the box with a chevron and a count. Finance and Unsorted are open, and Chase is shaded. Government is collapsed. "+ Add a service" sits under the last group. The guide ends with its sources and the date they were checked. Task tabs, redrawn 2026-11-06: the guide has Change email (Suggested), Other emails, Unsubscribe, Delete account, and Add a task. Each row tags its suggested task, and the help says the tags are a suggestion.
27. **gm-accounts-source-hover** (GM-16, APP-24). The same checklist as `gm-accounts`, with the pointer on a source. A tip shows the whole address. Keyboard focus shows the same tip.
28. **gm-accounts-tell** (GM-19, GM-20). Chunk 16, Fastmail. The Tell your contacts tab. The help says who can be told, that one message goes to each person from the new address, only after confirming, and that telling nobody still finishes. Who to tell: a search, Pick all and Pick none, and the contacts from the archive with a checkbox, name, and address. A contact with no email address is greyed and cannot be picked, with a count under the list. The message: subject and body, filled with the old and new addresses, both editable. "Send to 12 people" and "Finish without telling anyone".
29. **gm-accounts-tell-confirm** (GM-20). The send confirmation over the tab. It gives the recipient count, says each person gets their own message from the new address with that subject and that a message cannot be taken back, lists the first names, and names the SMTP server it will connect to. "Back to the message" and "Send 12 messages".
30. **gm-accounts-tell-sent** (GM-20). After sending. "10 of 12 sent", "2 failed", and "Retry the 2". A table of each person, address, and result. Failed rows use the "!" pattern with the server's reason. A line says more people can be told later and those already told show as sent.
31. **gm-accounts-tell-guided** (GM-19, GM-20). Chunk 16, Proton. The same list and message. The help says the app cannot send from Proton and nothing is sent from here. Four steps: open Proton's new message, copy the addresses for Bcc, copy the subject and the message, and "I sent it to 12 people".
32. **gm-accounts-added** (GM-17, GM-18, GM-27, GM-32). A quiet Export button sits at the right end of the tab row. The user added Lumen Ferry by name. It is in Unsorted under Riverside Climbing, says "You added this", and is open. The detail says the user added it and there is no mail behind it. It has no guide yet, with Write a guide, and Remove sits on the right of the header. The add field is open again under the list with "Harbor Pottery" typed, Add, and Cancel. Finance and Government are collapsed. The counts and the tab count include Lumen Ferry.
33. **gm-accounts-send** (GM-33). The same as `gm-accounts-added`, with Downlink installed. "Send to Downlink" with the forward arrow sits beside Export at the right end of the tab row. It opens `app-handover`.
34. **gm-confirm-remove-service** (GM-32). The Remove confirm over the checklist, shown with placeholder panels behind the dim. "Remove Lumen Ferry?" says it comes off the checklist and that its status and any guide the user wrote are deleted from this computer. It also says this does not contact Lumen Ferry. Keep it, or Remove.
35. **gm-accounts-no-guide** (GM-16, GM-17, GM-31, GM-32). The same checklist as `gm-accounts`, with Riverside Climbing open and shaded. We have no guide, so the user pasted one note. "Why it is on your list" shows the count, the years, and the domain seen here, with the address behind "+1". The note sits in the same bordered box as a guide, titled "Your note", with no sections or buttons. A line under it says the note is theirs and stays on this computer. Use sections, Edit, and Clear sit on the right of the header. With task tabs (2026-11-06): no tab is suggested for an Unsorted service, and the note is for Change email.
36. **gm-accounts-task-gap** (GM-16, GM-31, GM-34). Chase on Delete account, a task our sources do not cover, as no guide covers it (chunk 35b). The tab says so, with Chase help and Write my own. Change email stays marked suggested.
37. **gm-accounts-other-emails** (GM-16, GM-34). Chase on Other emails: one section of one sentence and one link, with its sources (chunk 35b).
38. **gm-accounts-unsubscribe** (GM-15, GM-16, GM-34). Harbor Weekly, a newsletter, open on its suggested Unsubscribe tab. "From your mail" offers the unsubscribe link from its latest mail that has one, with the whole address and its host in bold, opening in the browser, and says the link stays on this computer and is not in an export. Our guide covers no other tab for a newsletter.
39. **gm-accounts-help-hidden** (GM-13, GM-14, GM-16, APP-24). The same checklist as `gm-accounts`, after Hide. The help strip is gone and "About this step" sits at the right end of the tabs to bring it back. Chase shows the same "Why it is on your list" block and the same guide box. The list and the detail move up.
40. **gm-accounts-own-guide** (GM-16, GM-31, APP-24). The same checklist as `gm-accounts`. Chase has our guide, but the user wrote sections of their own, so theirs are shown, with Edit and "Use our guide" in the header. The Chase row says "Your own guide", and the address chip says "+2". Under "Why it is on your list", a slim note says our guide was updated, with View and "Use our guide". Where you change it is collapsed and shows "1 link". Your steps is open, with two numbered steps and an Email page button. Under the guide box, a line says the guide is the user's, it stays on this computer, and Use our guide brings ours back. Its sources came from a saved proposal, so they read "Sources for the first version". With task tabs (2026-11-06): mine is on Change email, the update note names that task, and Card alerts is a task I added.
41. **gm-accounts-edit-guide** (GM-31, APP-24). Edit guide was pressed on Chase. The detail becomes the editor, and the status buttons step aside until Save or Cancel. The header says "Editing your guide". A switch picks Sections or One note, and the line beside it says it starts from our guide. The sections sit in the guide's bordered box. Where to change it is open: its heading is a field, a Paragraph or Steps switch sets how its text shows, the text is a field, and each link button is a label field and an address field with ×, then "+ Add a link button". Steps and "If the code does not arrive" are closed and show "3 steps" and "2 steps". Every section has up and down arrows, dimmed where it cannot move, and Remove. "+ Add a section" sits under the box. The footer says theirs stays on this computer and Use our guide brings ours back, with Cancel and Save. Not drawn: a section switched to Steps shows one numbered field per step with "+ Add a step", One note shows one text box, and an address that is not a web address shows "Use a web address" under its field while Save waits. Sources from a saved proposal can be removed with ×. There is no way to add one. Redrawn 2026-11-06: editing Card alerts, a task I added, with its name, Remove this task, and no sources. Our four tabs stay as they are.
42. **gm-accounts-reorder** (GM-14, GM-15). The checklist in reorder mode, opened from the list toolbar. The toolbar says "Your order", with "Use the suggested order" and Done. A line under it says a service or a whole group can be moved. Each group is a bordered box. Each group heading and each row has up and down arrows, dimmed where they cannot move. There is no chevron and no add link. Government was moved above Finance, so no group says "Suggested first". Chase is open, and "Change category" has opened a menu of the nine categories with Finance ticked. The list scrolls, so Unsorted runs past the bottom. The detail is otherwise the same as `gm-accounts`.
43. **gm-accounts-scan** (GM-13). The scan tab at 48%. "About the scan" says it reads who wrote, who you wrote to, and the subject, that deleted mail cannot be found, and that a missed service can be added by name. Progress with messages read and services found so far, and Pause. Found so far, newest first. Each row shows the count, the years, and the kinds, including one found because you wrote to them, and its category. Open checklist, which fills in as the scan goes. The shell Activity box shows the scan.

## Finish

<table>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish.png"><img src="finish/gm-finish.png" alt="gm-finish" width="100%"></a><br><b>44. gm-finish</b><br>GM-21, GM-22, GM-23</td>
<td width="50%" valign="top"><a href="finish/gm-confirm-retire.png"><img src="finish/gm-confirm-retire.png" alt="gm-confirm-retire" width="100%"></a><br><b>45. gm-confirm-retire</b><br>GM-23</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish-watch.png"><img src="finish/gm-finish-watch.png" alt="gm-finish-watch" width="100%"></a><br><b>46. gm-finish-watch</b><br>GM-21</td>
<td width="50%" valign="top"><a href="finish/gm-finish-watch-takeout.png"><img src="finish/gm-finish-watch-takeout.png" alt="gm-finish-watch-takeout" width="100%"></a><br><b>47. gm-finish-watch-takeout</b><br>GM-21</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish-backup.png"><img src="finish/gm-finish-backup.png" alt="gm-finish-backup" width="100%"></a><br><b>48. gm-finish-backup</b><br>GM-22</td>
<td width="50%" valign="top"><a href="finish/gm-confirm-skip-backup.png"><img src="finish/gm-confirm-skip-backup.png" alt="gm-confirm-skip-backup" width="100%"></a><br><b>49. gm-confirm-skip-backup</b><br>GM-22</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish-retire-waiting.png"><img src="finish/gm-finish-retire-waiting.png" alt="gm-finish-retire-waiting" width="100%"></a><br><b>50. gm-finish-retire-waiting</b><br>GM-22, GM-23</td>
<td width="50%" valign="top"><a href="finish/gm-finish-done.png"><img src="finish/gm-finish-done.png" alt="gm-finish-done" width="100%"></a><br><b>51. gm-finish-done</b><br>GM-21, GM-23</td>
</tr>
</table>

44. **gm-finish** (GM-21, GM-22, GM-23). Retire open. Takeout is done. Keep dormant (selected) or delete the mailbox. The watch step shows 2 new services to review. "About retiring Gmail" sits at the top of the pane.
45. **gm-confirm-retire** (GM-23). Dialog over Finish. What stays in the Google account and what is kept. Keep Gmail dormant, or Continue to Google (the user deletes on Google's own page). The Finish page behind the dim shows the help strip.
46. **gm-finish-watch** (GM-21). Chunk 17, Fastmail. Watch open. The help says the senders of mail Gmail forwards are read at launch and while the app is open, and nothing is added until accepted. A line with the last check and Check now. New services, each with its sender, count, first date, and kind, and Dismiss or Add to Accounts. An added one starts as To do. One dismissed earlier stays dismissed, with Show dismissed. Stop watching, and a line that watching goes on after finishing.
47. **gm-finish-watch-takeout** (GM-21). Chunk 17, Proton. The new mailbox cannot be read. The help says a newer Takeout is read only for new senders, and the Prepare archive and the move stay. Two steps: open Google Takeout, and choose a newer archive, with the date of the last one read. The proposals list is the same.
48. **gm-finish-backup** (GM-22). Chunk 17. Backup open, not started. The help says Takeout is Google's copy of the whole account and the app's copy is mail, contacts, and calendar only. Three steps: open Takeout with every product ticked, wait for Google's link, keep the parts off this computer. What this plugin does not back up. Mark the backup done, or Skip the backup. Retire says it waits for the backup.
49. **gm-confirm-skip-backup** (GM-22). Dialog over Finish. The app's copy is not a full Google account archive. What is not saved without Takeout, and what is kept. Back to the backup, or Skip it.
50. **gm-finish-retire-waiting** (GM-22, GM-23). Chunk 17. Retire open before the backup is done or skipped. A line says Retire waits for the backup, with Go to the backup. The still-to-do count with Go to Accounts. Both choices are dimmed, and Finish is disabled.
51. **gm-finish-done** (GM-21, GM-23). Chunk 17. Finished after Continue to Google. The pill says Done. The move is finished, the deletion was started on Google's page on a date, and the app cannot see whether Google finished it. The still-to-do count with Go to Accounts. Open Google's delete page again, and a line that watching goes on until stopped.

## Assistant

<table>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-closed.png"><img src="assistant/gm-ai-closed.png" alt="gm-ai-closed" width="100%"></a><br><b>52. gm-ai-closed</b><br>APP-15</td>
<td width="50%" valign="top"><a href="assistant/gm-ai-panel.png"><img src="assistant/gm-ai-panel.png" alt="gm-ai-panel" width="100%"></a><br><b>53. gm-ai-panel</b><br>APP-15, APP-29, APP-31</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-instructions.png"><img src="assistant/gm-ai-instructions.png" alt="gm-ai-instructions" width="100%"></a><br><b>54. gm-ai-instructions</b><br>APP-29, APP-31</td>
<td width="50%" valign="top"><a href="assistant/gm-ai-cloud.png"><img src="assistant/gm-ai-cloud.png" alt="gm-ai-cloud" width="100%"></a><br><b>55. gm-ai-cloud</b><br>APP-14, APP-31</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-no-model.png"><img src="assistant/gm-ai-no-model.png" alt="gm-ai-no-model" width="100%"></a><br><b>56. gm-ai-no-model</b><br>APP-13, APP-30</td>
<td width="50%" valign="top"><a href="assistant/gm-prepare-ai.png"><img src="assistant/gm-prepare-ai.png" alt="gm-prepare-ai" width="100%"></a><br><b>57. gm-prepare-ai</b><br>GM-05</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-accounts-ai.png"><img src="assistant/gm-accounts-ai.png" alt="gm-accounts-ai" width="100%"></a><br><b>58. gm-accounts-ai</b><br>GM-28, GM-29, APP-24</td>
<td width="50%" valign="top"><a href="assistant/gm-accounts-ai-find.png"><img src="assistant/gm-accounts-ai-find.png" alt="gm-accounts-ai-find" width="100%"></a><br><b>59. gm-accounts-ai-find</b><br>GM-29, APP-32</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-tool-ask.png"><img src="assistant/gm-ai-tool-ask.png" alt="gm-ai-tool-ask" width="100%"></a><br><b>60. gm-ai-tool-ask</b><br>APP-33, GM-29</td>
<td width="50%" valign="top"><a href="assistant/gm-ai-reply.png"><img src="assistant/gm-ai-reply.png" alt="gm-ai-reply" width="100%"></a><br><b>61. gm-ai-reply</b><br>APP-29, GM-05</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-confirm-replace-guide.png"><img src="assistant/gm-confirm-replace-guide.png" alt="gm-confirm-replace-guide" width="100%"></a><br><b>62. gm-confirm-replace-guide</b><br>GM-29, GM-31</td>
<td width="50%" valign="top"><a href="assistant/gm-accounts-ai-why.png"><img src="assistant/gm-accounts-ai-why.png" alt="gm-accounts-ai-why" width="100%"></a><br><b>63. gm-accounts-ai-why</b><br>GM-28</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-accounts-tell-ai.png"><img src="assistant/gm-accounts-tell-ai.png" alt="gm-accounts-tell-ai" width="100%"></a><br><b>64. gm-accounts-tell-ai</b><br>GM-30</td>
<td width="50%" valign="top"><a href="assistant/gm-accounts-tell-draft.png"><img src="assistant/gm-accounts-tell-draft.png" alt="gm-accounts-tell-draft" width="100%"></a><br><b>65. gm-accounts-tell-draft</b><br>GM-30</td>
</tr>
</table>

52. **gm-ai-closed** (APP-15). The assistant is on and the panel closed. The button sits in the window's top right corner, outlined.
53. **gm-ai-panel** (APP-15, APP-29, APP-31). The panel open, with the button filled in the same corner. The model list and where it runs, "What this helper is told", and a conversation. The recommendation card shows only before a model is picked (APP-30), as in `gm-ai-no-model`. Says the model runs on this computer.
54. **gm-ai-instructions** (APP-29, APP-31). The plugin's instructions opened, read only. An Ollama model on another computer, so the chip and the footer say where text goes.
55. **gm-ai-cloud** (APP-14, APP-31). The model changed to a cloud one in the same chat. The earlier reply stays on screen, a note says it is not sent and the model starts from here, and the foot names the address.
56. **gm-ai-no-model** (APP-13, APP-30). No model yet. Says the helper cannot answer and the plugin still works, with the recommendation card and a pointer to Settings.
57. **gm-prepare-ai** (GM-05). The same list, with one "Ask about these providers" button above it. The panel is open: the user asked a question, the answer uses the rows on screen, and suggested prompts sit above the text box: compare the first two rows, own domain, and encryption. With one row on the list, the compare prompt is left out. No Explain on the rows. The list and the pick are not changed. The help strip sits under the title and the Ask button, beside the panel.
58. **gm-accounts-ai** (GM-28, GM-29, APP-24). The same checklist as `gm-accounts`, with the panel open on a proposal. The detail is narrower, so "Why it is on your list" stacks the facts, the address chips, and "Explain why it was flagged". The guide box has the same sections and buttons, with "Check for newer steps" on the right of the Steps header. A fixed line says the user's tool was used. The proposal is in the guide's own box. Each link shows its whole address, with the host in bold, and an address outside the seen domains is marked. "Save as my guide" is an accent button in the panel, and a line under it says to check each address and that nothing on the left changes until the user saves. The panel's last line says the service name goes to the tool. A link that is not https gets a line saying Save leaves it out, in the same place as the mark. The guide, category, and status stay until then. The help strip stays above the list, beside the panel. The step help is shown hidden, so the checklist fits beside the panel. The proposal ends with Sources, each with its whole address, and only addresses the tool returned.
59. **gm-accounts-ai-find** (GM-29, APP-32). Chunk 20e. A service with no guide, with "Find a guide" beside "Write a guide". No tool is connected, so the panel says so above the proposal and says it may be out of date. With task tabs (2026-11-06): Find is for Change email, the tab on screen, and Save stores it for that tab.
60. **gm-ai-tool-ask** (APP-33, GM-29). Chunk 25. Find a guide, with Search the web on Ask each time. The panel shows exactly what will be sent and to which server, with Send and Not this time.
61. **gm-ai-reply** (APP-29, GM-05). Chunk 20e. A compare reply laid out with a table, a heading, and a list, on the panel with no box.
62. **gm-confirm-replace-guide** (GM-29, GM-31). Save when the user already wrote a guide. Says what is deleted, and that our guide stays.
63. **gm-accounts-ai-why** (GM-28). Chunk 20d. `gm-accounts-ai` with the panel open on "Explain why it was flagged". The label says the topic is this row, the answer sits beside the row, and a fixed line says the category and status are not changed. "Check for newer steps" arrives with GM-29 in 20e.
64. **gm-accounts-tell-ai** (GM-30). Chunk 20d. `gm-accounts-tell` with AI on: "Draft with the assistant" beside the Message label, and a line saying a draft uses only the two addresses and this message, and where it runs. With a model on another computer, the line names that computer.
65. **gm-accounts-tell-draft** (GM-30). Chunk 20d. The draft is in the message box. "Back to the template" replaces the button, and the line says the assistant drafted it, to check both addresses, and that nothing is sent until the user confirms.
