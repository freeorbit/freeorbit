# Uplink screens: storyboard

Written by `wf design storyboard` from [the screen list](../../../plugins/uplink/design/screens.md). Do not edit it by hand. The frames are in the order a user meets them, two to a row. Open a picture for its full size, and read what it shows in the list under its grid.

Contents: [Overview](#overview) (4) · [Prepare](#prepare) (17) · [Move](#move) (16) · [Accounts](#accounts) (27) · [Guides](#guides) (22) · [Finish](#finish) (10) · [Assistant](#assistant) (16)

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

1. **gm-overview** (APP-10, GM-01). Nothing started.
   - Prepare is suggested next; its first step is Bring in your Takeout
   - Accounts says it needs a Takeout archive
   - Move, Accounts, and Finish say what they need, and still open
   - "About this plugin" under the header
2. **gm-overview-running** (GM-07, GM-13). Chunk 14b, for Fastmail.
   - Prepare done: the Takeout read, read-only
   - Mail copying at 62%, on Move, the summary strip, and Activity
   - Accounts suggested next, since the scan runs while mail copies
   - "About this plugin" under the header
3. **gm-overview-waiting** (GM-07, GM-11, GM-18). Chunk 14b, for Fastmail.
   - Prepare done, with the same Takeout line
   - Move waits on forwarding being confirmed in Fastmail, and has a failed folder (D-GM-107)
   - Move is suggested next; Accounts shows 90 of 142 handled
   - "About this plugin" under the header
4. **gm-overview-guided** (GM-07, GM-08, GM-09, GM-10). Chunk 14, for Proton; nothing runs, since Proton does the import.
   - Prepare done; Move waits on you and is suggested next
   - Mail file saved, waiting on import; contacts imported
   - Calendar not started; the check comes after an import
   - "Open Mail" is the accent button; Accounts shows 90 of 142

## Prepare

<table>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare.png"><img src="prepare/gm-prepare.png" alt="gm-prepare" width="100%"></a><br><b>5. gm-prepare</b><br>GM-01, GM-02, GM-03, GM-04</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-size-none.png"><img src="prepare/gm-prepare-size-none.png" alt="gm-prepare-size-none" width="100%"></a><br><b>6. gm-prepare-size-none</b><br>GM-02</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-providers-loading.png"><img src="prepare/gm-prepare-providers-loading.png" alt="gm-prepare-providers-loading" width="100%"></a><br><b>7. gm-prepare-providers-loading</b><br>GM-03</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-providers-failed.png"><img src="prepare/gm-prepare-providers-failed.png" alt="gm-prepare-providers-failed" width="100%"></a><br><b>8. gm-prepare-providers-failed</b><br>GM-03</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-done.png"><img src="prepare/gm-prepare-done.png" alt="gm-prepare-done" width="100%"></a><br><b>9. gm-prepare-done</b><br>GM-01, GM-05, GM-06</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-setup.png"><img src="prepare/gm-prepare-setup.png" alt="gm-prepare-setup" width="100%"></a><br><b>10. gm-prepare-setup</b><br>GM-06, APP-23</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-setup-none.png"><img src="prepare/gm-prepare-setup-none.png" alt="gm-prepare-setup-none" width="100%"></a><br><b>11. gm-prepare-setup-none</b><br>GM-06</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-setup-refused.png"><img src="prepare/gm-prepare-setup-refused.png" alt="gm-prepare-setup-refused" width="100%"></a><br><b>12. gm-prepare-setup-refused</b><br>GM-06</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-own-domain.png"><img src="prepare/gm-prepare-own-domain.png" alt="gm-prepare-own-domain" width="100%"></a><br><b>13. gm-prepare-own-domain</b><br>GM-24</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-imap.png"><img src="prepare/gm-prepare-imap.png" alt="gm-prepare-imap" width="100%"></a><br><b>14. gm-prepare-imap</b><br>GM-26, GM-01</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-imap-refused.png"><img src="prepare/gm-prepare-imap-refused.png" alt="gm-prepare-imap-refused" width="100%"></a><br><b>15. gm-prepare-imap-refused</b><br>GM-26</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-imap-connected.png"><img src="prepare/gm-prepare-imap-connected.png" alt="gm-prepare-imap-connected" width="100%"></a><br><b>16. gm-prepare-imap-connected</b><br>GM-26, GM-02</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-missing.png"><img src="prepare/gm-prepare-missing.png" alt="gm-prepare-missing" width="100%"></a><br><b>17. gm-prepare-missing</b><br>GM-01</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-files.png"><img src="prepare/gm-prepare-files.png" alt="gm-prepare-files" width="100%"></a><br><b>18. gm-prepare-files</b><br>GM-01</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-files-gap.png"><img src="prepare/gm-prepare-files-gap.png" alt="gm-prepare-files-gap" width="100%"></a><br><b>19. gm-prepare-files-gap</b><br>GM-01</td>
<td width="50%" valign="top"><a href="prepare/gm-prepare-files-refused.png"><img src="prepare/gm-prepare-files-refused.png" alt="gm-prepare-files-refused" width="100%"></a><br><b>20. gm-prepare-files-refused</b><br>GM-01</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/gm-prepare-files-replace.png"><img src="prepare/gm-prepare-files-replace.png" alt="gm-prepare-files-replace" width="100%"></a><br><b>21. gm-prepare-files-replace</b><br>GM-01</td>
</tr>
</table>

5. **gm-prepare** (GM-01, GM-02, GM-03, GM-04). Choose a provider open.
   - One row per provider: radio, name, and what it is chosen for
   - Then privacy, price, own domain, encryption, and storage
   - Nothing scored or sorted; a later provider is another row
   - Proton Mail selected; nothing saved until "Use Proton Mail"
   - Bring in your Takeout done, read-only, with Add more files and Forget this archive
   - Size of the job calls its counts a snapshot
   - "About choosing a provider" at the top
6. **gm-prepare-size-none** (GM-02). Size of the job with nothing read.
   - Help, then an empty Placeholder saying when the size shows (39c)
7. **gm-prepare-providers-loading** (GM-03). Choose a provider while the list loads.
   - A loading Placeholder under the title (39c)
8. **gm-prepare-providers-failed** (GM-03). The provider list could not be read (D-DS-191).
   - LoadFailed, with Try again
9. **gm-prepare-done** (GM-01, GM-05, GM-06). Prepare finished, with every step done.
   - Next: Move in the header goes straight to the next part (37n)
   - The steps can still be opened
10. **gm-prepare-setup** (GM-06, APP-23). Set up the new account, for Proton Mail, waiting on you.
   - Help: what to do on Proton's site and what this app cannot do
   - The user can leave and pick up here later
   - Step 1: open the signup page (outbound)
   - Step 2: pick an address and plan; Proton may ask to pay or verify
   - Step 3: the address field, "Use this address" dimmed
   - "After this step": Move copies and forwards to this address
   - Nothing is saved, so reopening is the resume
   - Not drawn: the saved address with Change, and a re-pick note
11. **gm-prepare-setup-none** (GM-06). Set up the new account with no provider picked.
   - An empty Placeholder: pick one first, with Choose a provider (39c)
12. **gm-prepare-setup-refused** (GM-06). The same step, with `you@` in the field.
   - The field has the stronger border
   - A "!" line: not a full address, needs a name, @, and domain
   - "Use this address" stays dimmed; no danger color, as nothing is deleted
13. **gm-prepare-own-domain** (GM-24). The same step, with an own-domain address.
   - Step 2: an "Using your own domain" note with an Advanced pill
   - Add the domain at Proton and change DNS; this app does neither
   - The field holds `tomas@okafor.example.org`, and the hint mentions own domains
   - "Use this address" is the accent button
14. **gm-prepare-imap** (GM-26, GM-01). Chunk 18: Prepare's first step, "Bring in your mail", with two boxes.
   - "From a Takeout archive": Choose the archive, Open Google Takeout
   - "Or connect to Gmail with IMAP", tagged Advanced, mail only
   - The Gmail address and an empty app-password field
   - Make an app password at Google
   - A box naming `imap.gmail.com`, read-only and the keychain, with Allow and connect
   - The page scrolls when the window is short
15. **gm-prepare-imap-refused** (GM-26). The same after Gmail refused the password.
   - The field has the stronger border
   - A "!" line: use an app password, 16 letters, not the Google password
   - Allow and connect dimmed until the field changes; no danger color
16. **gm-prepare-imap-connected** (GM-26, GM-02). Connected, read-only, in the step note and the pill.
   - "Gmail over IMAP": account, server, folders, and live counts
   - Count again, and Disconnect, which forgets the app password
   - The size step reads "live"
   - "After this step": size, scan, and copy read from IMAP
   - Contacts and calendars need a Takeout or a skip
   - The aside names the connection with Disconnect
17. **gm-prepare-missing** (GM-01). The first step after the picked archive was moved or deleted.
   - A red line: takeout-001.zip is no longer where it was picked
   - Choose the archive again, and Forget this archive
   - The rest of the step as `gm-prepare-imap`
18. **gm-prepare-files** (GM-01). Bring in your mail with two Takeout files chosen, nothing read yet.
   - A list: each file's name, what it holds, its size, and Remove
   - A line offers the export's other file in the folder, with Add it
   - Read 2 files, Add more files, Open Google Takeout
   - Nothing is read until Read
19. **gm-prepare-files-gap** (GM-01). Three files chosen, part 2 of the mail set not among them.
   - A "!" line names the missing file
   - Its mail would not be read
   - The read button says Read anyway
20. **gm-prepare-files-refused** (GM-01). A file with mail from another export was not added.
   - A "!" line names it and says mail comes from one export
   - The list keeps the two files of the first export
21. **gm-prepare-files-replace** (GM-01). After the read, a file with mail from another export was added.
   - A dialog: Replace your mail?
   - It names the file and the messages it replaces
   - Every file is read again
   - Keep my mail, and Replace and read again
   - Behind it, the read-only line: the export, 3 files, their size
   - Add more files and Forget this archive

## Move

<table>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-imap-contacts.png"><img src="move/gm-move-imap-contacts.png" alt="gm-move-imap-contacts" width="100%"></a><br><b>22. gm-move-imap-contacts</b><br>GM-26, GM-08</td>
<td width="50%" valign="top"><a href="move/gm-move.png"><img src="move/gm-move.png" alt="gm-move" width="100%"></a><br><b>23. gm-move</b><br>GM-07, GM-08, GM-09</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-failed.png"><img src="move/gm-move-failed.png" alt="gm-move-failed" width="100%"></a><br><b>24. gm-move-failed</b><br>GM-07</td>
<td width="50%" valign="top"><a href="move/gm-move-needs-prepare.png"><img src="move/gm-move-needs-prepare.png" alt="gm-move-needs-prepare" width="100%"></a><br><b>25. gm-move-needs-prepare</b><br>GM-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-forward.png"><img src="move/gm-move-forward.png" alt="gm-move-forward" width="100%"></a><br><b>26. gm-move-forward</b><br>GM-11</td>
<td width="50%" valign="top"><a href="move/gm-move-forward-on.png"><img src="move/gm-move-forward-on.png" alt="gm-move-forward-on" width="100%"></a><br><b>27. gm-move-forward-on</b><br>GM-11</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-filters.png"><img src="move/gm-move-filters.png" alt="gm-move-filters" width="100%"></a><br><b>28. gm-move-filters</b><br>GM-12</td>
<td width="50%" valign="top"><a href="move/gm-move-filters-none.png"><img src="move/gm-move-filters-none.png" alt="gm-move-filters-none" width="100%"></a><br><b>29. gm-move-filters-none</b><br>GM-12</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-connect.png"><img src="move/gm-move-connect.png" alt="gm-move-connect" width="100%"></a><br><b>30. gm-move-connect</b><br>GM-07</td>
<td width="50%" valign="top"><a href="move/gm-move-connect-refused.png"><img src="move/gm-move-connect-refused.png" alt="gm-move-connect-refused" width="100%"></a><br><b>31. gm-move-connect-refused</b><br>GM-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-imap-ready.png"><img src="move/gm-move-imap-ready.png" alt="gm-move-imap-ready" width="100%"></a><br><b>32. gm-move-imap-ready</b><br>GM-07</td>
<td width="50%" valign="top"><a href="move/gm-move-check-imap.png"><img src="move/gm-move-check-imap.png" alt="gm-move-check-imap" width="100%"></a><br><b>33. gm-move-check-imap</b><br>GM-10</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-guided.png"><img src="move/gm-move-guided.png" alt="gm-move-guided" width="100%"></a><br><b>34. gm-move-guided</b><br>GM-07</td>
<td width="50%" valign="top"><a href="move/gm-move-contacts.png"><img src="move/gm-move-contacts.png" alt="gm-move-contacts" width="100%"></a><br><b>35. gm-move-contacts</b><br>GM-08</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="move/gm-move-calendar.png"><img src="move/gm-move-calendar.png" alt="gm-move-calendar" width="100%"></a><br><b>36. gm-move-calendar</b><br>GM-09</td>
<td width="50%" valign="top"><a href="move/gm-move-check.png"><img src="move/gm-move-check.png" alt="gm-move-check" width="100%"></a><br><b>37. gm-move-check</b><br>GM-10</td>
</tr>
</table>

22. **gm-move-imap-contacts** (GM-26, GM-08). Move with Gmail over IMAP and no archive.
   - Mail is ready from IMAP
   - Contacts open: IMAP carries mail only, so contacts need a Takeout
   - Bring in a Takeout on Prepare, or Skip contacts
   - Calendar says the same in the step list
   - Signed out in a screen run (D-DS-036)
23. **gm-move** (GM-07, GM-08, GM-09). Chunk 14b: the IMAP copy to mara.lindqvist@newmail.example.net.
   - Mail open, the copy paused partway, with Resume under the folders
   - Paused, as the app pauses a running copy at launch (D-GM-141)
   - Folders: copied, copying, failed with Retry, excluded with Include
   - Other steps listed with their status
   - "About copying mail" at the top; the folder count under the title
24. **gm-move-failed** (GM-07). Move when its state cannot be read.
   - A failed Placeholder: the reason, and Try again (39c)
25. **gm-move-needs-prepare** (GM-07). Move before Prepare is done.
   - An empty Placeholder: what is needed first, with Go to Prepare (39c)
26. **gm-move-forward** (GM-11). Chunk 15, Proton: forwarding, waiting on Google's confirmation.
   - Help: the user turns it on in Gmail; the app changes nothing
   - Step 1 done: add the address in Gmail's forwarding settings
   - Step 2: the mail may take minutes or land in Spam; "I confirmed it"
   - Step 3 greyed until then
27. **gm-move-forward-on** (GM-11). Forwarding recorded on: "On in Gmail", with "Steps to turn it off".
   - Steps 1 and 2 done; step 3 says what to turn on in Gmail
   - "Which did you pick in Gmail?": the app only remembers it
   - "I kept a copy in Gmail" (default), or "I chose not to keep one"
   - A line repeats the choice
   - New Gmail reaches the new address, and Finish uses it
   - Not drawn: the turn-off steps
28. **gm-move-filters** (GM-12). Filters and labels.
   - Help: nothing is recreated, and what the two marks mean
   - Filters with criteria, action, and "Recreate myself" or "Ignore"
   - A forwarding filter says to check it still makes sense
   - Labels with message counts and the same marks
   - Each list shows its first rows and "Show all"
29. **gm-move-filters-none** (GM-12). The same with no filters file in the archive.
   - A box: read them in Gmail's Filters settings (outbound)
   - Labels are still listed from the mail
30. **gm-move-connect** (GM-07). Chunk 14b, Fastmail: Mail before connecting.
   - Help: the app signs in and copies with an app password
   - The password stays in the keychain, and Gmail is unchanged
   - Server (`imap.fastmail.com`), sign in as, and app password
   - "Make an app password at Fastmail" (outbound)
   - An approval box: the server, the manifest reason, no other server
   - It asks again if the server changes; "Allow and connect"
31. **gm-move-connect-refused** (GM-07). The same after Fastmail refused the password.
   - The field has the stronger border
   - A "!" line: use an app password made for this app
   - "Allow and connect" dimmed until the password changes
32. **gm-move-imap-ready** (GM-07). Connected, before copying, with "Connected as ... · Change".
   - Folders: checkbox, count, and target (Inbox, Sent, Archive, or new)
   - Select all and Deselect all above the folders (37n)
   - Spam left out
   - An existing folder gets mail added; nothing there is deleted
   - A box with the copy count; "Start copying" (no estimate, D-GM-107)
33. **gm-move-check-imap** (GM-10). The check over IMAP, with "Count again".
   - One row per folder: archive against Fastmail's count
   - Contacts with a typed count; the calendar skipped
   - Archived is 1 fewer: Fastmail turned one away as too large
   - "Retry the folder" and "Accept and continue"
34. **gm-move-guided** (GM-07). Chunk 14: Mail for Proton, before the import.
   - Help: the app saves one file for Proton's import; Gmail unchanged
   - Folders: checkbox, count, and Included or Left out; Spam out
   - A message stays if any of its folders is ticked
   - Save the mail file, open Proton's import page (outbound)
   - "I imported it", dimmed until the file is saved
35. **gm-move-contacts** (GM-08). Chunk 14: Contacts, the file saved, with "Skip contacts".
   - Step 1: the saved file, its folder, the count, and Save again
   - Open Proton's contacts (outbound)
   - "I imported them" is the accent button
   - A failed import is retried by saving again; existing contacts stay
36. **gm-move-calendar** (GM-09). Chunk 14: Calendar, before saving, with "Skip calendars".
   - Three calendars with checkbox and event count, one left out
   - Save 2 calendars as iCal, open Proton's calendar (outbound)
   - "I imported them", dimmed
37. **gm-move-check** (GM-10). Chunk 14: check the copy.
   - Table: what, saved from Gmail, in Proton, and result
   - Mail and contacts use typed counts, since the app cannot read Proton
   - Mail 88 fewer, contacts the same, the calendar skipped
   - A mail box with "Back to Mail" and "Accept and continue"
   - Help: what each side counts, and why counts differ

## Accounts

<table>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts.png"><img src="accounts/gm-accounts.png" alt="gm-accounts" width="100%"></a><br><b>38. gm-accounts</b><br>GM-34, GM-14, GM-15, GM-16, GM-17, GM-18, GM-31, APP-24</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-source-hover.png"><img src="accounts/gm-accounts-source-hover.png" alt="gm-accounts-source-hover" width="100%"></a><br><b>39. gm-accounts-source-hover</b><br>GM-16, APP-24</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-search.png"><img src="accounts/gm-accounts-search.png" alt="gm-accounts-search" width="100%"></a><br><b>40. gm-accounts-search</b><br>GM-18</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-checklist-none.png"><img src="accounts/gm-accounts-checklist-none.png" alt="gm-accounts-checklist-none" width="100%"></a><br><b>41. gm-accounts-checklist-none</b><br>GM-14</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell.png"><img src="accounts/gm-accounts-tell.png" alt="gm-accounts-tell" width="100%"></a><br><b>42. gm-accounts-tell</b><br>GM-19, GM-20</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-needs-archive.png"><img src="accounts/gm-accounts-tell-needs-archive.png" alt="gm-accounts-tell-needs-archive" width="100%"></a><br><b>43. gm-accounts-tell-needs-archive</b><br>GM-19</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-loading.png"><img src="accounts/gm-accounts-tell-loading.png" alt="gm-accounts-tell-loading" width="100%"></a><br><b>44. gm-accounts-tell-loading</b><br>GM-19</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-confirm.png"><img src="accounts/gm-accounts-tell-confirm.png" alt="gm-accounts-tell-confirm" width="100%"></a><br><b>45. gm-accounts-tell-confirm</b><br>GM-20</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-sent.png"><img src="accounts/gm-accounts-tell-sent.png" alt="gm-accounts-tell-sent" width="100%"></a><br><b>46. gm-accounts-tell-sent</b><br>GM-20</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-tell-guided.png"><img src="accounts/gm-accounts-tell-guided.png" alt="gm-accounts-tell-guided" width="100%"></a><br><b>47. gm-accounts-tell-guided</b><br>GM-19, GM-20</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-added.png"><img src="accounts/gm-accounts-added.png" alt="gm-accounts-added" width="100%"></a><br><b>48. gm-accounts-added</b><br>GM-17, GM-18, GM-27, GM-32</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-send.png"><img src="accounts/gm-accounts-send.png" alt="gm-accounts-send" width="100%"></a><br><b>49. gm-accounts-send</b><br>GM-33</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-confirm-remove-service.png"><img src="accounts/gm-confirm-remove-service.png" alt="gm-confirm-remove-service" width="100%"></a><br><b>50. gm-confirm-remove-service</b><br>GM-32</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-no-guide.png"><img src="accounts/gm-accounts-no-guide.png" alt="gm-accounts-no-guide" width="100%"></a><br><b>51. gm-accounts-no-guide</b><br>GM-16, GM-17, GM-31, GM-32</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-task-gap.png"><img src="accounts/gm-accounts-task-gap.png" alt="gm-accounts-task-gap" width="100%"></a><br><b>52. gm-accounts-task-gap</b><br>GM-16, GM-31, GM-34</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-other-emails.png"><img src="accounts/gm-accounts-other-emails.png" alt="gm-accounts-other-emails" width="100%"></a><br><b>53. gm-accounts-other-emails</b><br>GM-16, GM-34</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-unsubscribe.png"><img src="accounts/gm-accounts-unsubscribe.png" alt="gm-accounts-unsubscribe" width="100%"></a><br><b>54. gm-accounts-unsubscribe</b><br>GM-15, GM-16, GM-34</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-help-hidden.png"><img src="accounts/gm-accounts-help-hidden.png" alt="gm-accounts-help-hidden" width="100%"></a><br><b>55. gm-accounts-help-hidden</b><br>GM-13, GM-14, GM-16, APP-24</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-own-guide.png"><img src="accounts/gm-accounts-own-guide.png" alt="gm-accounts-own-guide" width="100%"></a><br><b>56. gm-accounts-own-guide</b><br>GM-16, GM-31, APP-24</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-edit-guide.png"><img src="accounts/gm-accounts-edit-guide.png" alt="gm-accounts-edit-guide" width="100%"></a><br><b>57. gm-accounts-edit-guide</b><br>GM-31, APP-24</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-reorder.png"><img src="accounts/gm-accounts-reorder.png" alt="gm-accounts-reorder" width="100%"></a><br><b>58. gm-accounts-reorder</b><br>GM-14, GM-15</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-suggested.png"><img src="accounts/gm-accounts-suggested.png" alt="gm-accounts-suggested" width="100%"></a><br><b>59. gm-accounts-suggested</b><br>GM-14, GM-15, GM-42</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-suggest.png"><img src="accounts/gm-accounts-suggest.png" alt="gm-accounts-suggest" width="100%"></a><br><b>60. gm-accounts-suggest</b><br>GM-42</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-merged.png"><img src="accounts/gm-accounts-merged.png" alt="gm-accounts-merged" width="100%"></a><br><b>61. gm-accounts-merged</b><br>GM-43, GM-14, GM-15</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-scan.png"><img src="accounts/gm-accounts-scan.png" alt="gm-accounts-scan" width="100%"></a><br><b>62. gm-accounts-scan</b><br>GM-13</td>
<td width="50%" valign="top"><a href="accounts/gm-accounts-scan-none.png"><img src="accounts/gm-accounts-scan-none.png" alt="gm-accounts-scan-none" width="100%"></a><br><b>63. gm-accounts-scan-none</b><br>GM-13</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="accounts/gm-accounts-scan-needs-archive.png"><img src="accounts/gm-accounts-scan-needs-archive.png" alt="gm-accounts-scan-needs-archive" width="100%"></a><br><b>64. gm-accounts-scan-needs-archive</b><br>GM-13</td>
</tr>
</table>

38. **gm-accounts** (GM-34, GM-14, GM-15, GM-16, GM-17, GM-18, GM-31, APP-24). The checklist, with "About the checklist" and Hide under the tabs.
   - "Search by name or domain" above the filters
   - Status counts, two filters, and the Reorder arrows icon in one row
   - Groups by category as bordered boxes; Finance and Unsorted open
   - Government collapsed; "+ Add a service" under the last group
   - Chase open and shaded, with "Change category ▾"
   - Why it is on your list: count, years, kinds, domains, "+2"
   - Task tabs: Change email (Suggested), Other emails, Unsubscribe, Delete account
   - Where to change it: Contact info and Security settings buttons
   - Steps open with number badges; a collapsed section shows "2 steps"
   - Edit guide in the header; sources and checked date at the end
   - Riverside Climbing has no guide yet
   - Each row's second line: its score's reasons, "Bills · account · active"
   - Rows end in icons: the guide, the category's source
   - No "To do" on rows under the To do filter
   - The help strip's legend names each icon
   - Beside the category pill: where it came from, "From our list"
39. **gm-accounts-source-hover** (GM-16, APP-24). The same checklist as `gm-accounts`, with the pointer on a source. A tip shows the whole address. Keyboard focus shows the same tip.
40. **gm-accounts-search** (GM-18). The checklist searched for a done service while the list shows To do.
   - The search field above the filters, "etsy" typed, with a clear button
   - No match in this filter; 1 more in other statuses or categories
   - "Search all services" clears the category and status filters
   - Nothing open on the right
41. **gm-accounts-checklist-none** (GM-14). The checklist with no services.
   - Help, then an empty Placeholder saying how it fills in
   - Add a service under it, at the foot (GM-32.1, D-DS-106) (39c)
42. **gm-accounts-tell** (GM-19, GM-20). Chunk 16, Fastmail: Tell your contacts.
   - Help: one message each from the new address, only after confirming
   - Telling nobody still finishes
   - Who to tell: search, Pick all, Pick none, and contacts with checkboxes
   - A contact with no email is greyed, with a count
   - The editable subject and body, with old and new addresses
   - "Send to 12 people" and "Finish without telling anyone"
43. **gm-accounts-tell-needs-archive** (GM-19). Tell your contacts with mail from IMAP only.
   - An empty Placeholder: contacts come with a Takeout, with Go to Prepare (39c)
44. **gm-accounts-tell-loading** (GM-19). Tell your contacts while the list loads.
   - A loading Placeholder in the tab (39c)
45. **gm-accounts-tell-confirm** (GM-20). The send confirmation over the tab.
   - The count: one message each, from the new address
   - A sent message cannot be taken back
   - The first names, and the SMTP server it will use
   - "Back to the message" and "Send 12 messages"
46. **gm-accounts-tell-sent** (GM-20). After sending: "10 of 12 sent", "2 failed", "Retry the 2".
   - A table of each person, address, and result
   - Failed rows use the "!" pattern with the server's reason
   - More people can be told later; those told show as sent
   - Known drift (D-GM-100): the app offers Go to Move
   - The mail stand-in is gone when the app runs
   - Signed out in a screen run (D-DS-036)
47. **gm-accounts-tell-guided** (GM-19, GM-20). Chunk 16, Proton: the same list and message.
   - Help: the app cannot send from Proton; nothing is sent here
   - Open Proton's new message, and copy the addresses for Bcc
   - Copy the subject and the message
   - "I sent it to 12 people"
48. **gm-accounts-added** (GM-17, GM-18, GM-27, GM-32). Lumen Ferry, added by name, open in Unsorted.
   - A quiet Export button at the right of the tab row
   - "You added this"; no mail behind it, no guide yet, Write a guide
   - Remove on the right of the header
   - The add field open again: "Harbor Pottery", Add, Cancel
   - Finance and Government collapsed; counts include Lumen Ferry
49. **gm-accounts-send** (GM-33). The same as `gm-accounts-added`, with Downlink installed. "Send to Downlink" with the forward arrow sits beside Export at the right end of the tab row. It opens `app-handover`.
50. **gm-confirm-remove-service** (GM-32). The Remove confirm over the checklist, with placeholders behind the dim.
   - "Remove Lumen Ferry?": off the checklist, status and own guide deleted
   - It does not contact Lumen Ferry
   - Keep it, or Remove
51. **gm-accounts-no-guide** (GM-16, GM-17, GM-31, GM-32). `gm-accounts` with Riverside Climbing open: no guide, so the user pasted a note.
   - Why it is on your list: count, years, domain, and "+1"
   - "Your note" in the guide box, with no sections or buttons
   - The note is theirs and stays on this computer
   - Use sections, Edit, and Clear in the header
   - No suggested tab for Unsorted; the note is for Change email
52. **gm-accounts-task-gap** (GM-16, GM-31, GM-34). Chase on Delete account, a task no source covers (chunk 35b).
   - The tab says so, with Chase help and Write my own
   - Change email stays marked suggested
53. **gm-accounts-other-emails** (GM-16, GM-34). Chase on Other emails: one section of one sentence and one link, with its sources (chunk 35b).
54. **gm-accounts-unsubscribe** (GM-15, GM-16, GM-34). Harbor Weekly, a newsletter, on its suggested Unsubscribe tab.
   - "From your mail": the unsubscribe link from its latest mail
   - The whole address with the host in bold, opening in the browser
   - The link stays on this computer and is not exported
   - No other tab has our guide for a newsletter
55. **gm-accounts-help-hidden** (GM-13, GM-14, GM-16, APP-24). `gm-accounts` after Hide.
   - The help strip is gone
   - "About this step" at the right of the tabs brings it back
   - Chase's block and guide are the same; the list and detail move up
56. **gm-accounts-own-guide** (GM-16, GM-31, APP-24). `gm-accounts`, with Chase showing the user's own sections.
   - Edit and "Use our guide" in the header; the row says "Your own guide"
   - A slim note: our guide was updated, with View and Use our guide
   - Where you change it collapsed, showing "1 link"
   - Your steps open: two numbered steps and an Email page button
   - The guide is theirs, stays here, and Use our guide brings ours back
   - Sources read "Sources for the first version"
   - Task tabs: mine on Change email; Card alerts is a task I added
57. **gm-accounts-edit-guide** (GM-31, APP-24). Edit guide on Chase: the detail becomes the editor.
   - Status buttons step aside; the header says "Editing your guide"
   - A Sections or One note switch, starting from our guide
   - Each section: heading field, Paragraph or Steps, text, and link fields
   - "+ Add a link button"; closed sections show their step counts
   - Up and down arrows, dimmed at the ends, and Remove
   - "+ Add a section"; Cancel and Save in the footer
   - Not drawn: Steps fields, One note, and "Use a web address"
   - Proposal sources can be removed with ×, never added
   - Redrawn 2026-11-06: editing Card alerts, my own task
58. **gm-accounts-reorder** (GM-14, GM-15). The checklist in reorder mode.
   - "Your order", with "Use the suggested order" and Done
   - A service or a whole group can be moved
   - Up and down arrows on every heading and row, dimmed at the ends
   - No chevron and no add link
   - Government moved above Finance, so nothing says "Suggested first"
   - Chase's "Change category" menu open: nine categories, Finance ticked
   - Unsorted runs past the bottom
59. **gm-accounts-suggested** (GM-14, GM-15, GM-42). The checklist after Suggest categories, AI on.
   - "Suggest categories" beside Export
   - A strip: 12 suggested, with Show them and Confirm all 12
   - Health open: two rows ending in the sparkles icon
   - Harbor Health Fund open: "Suggested by the assistant" and Confirm
   - No guide yet
60. **gm-accounts-suggest** (GM-42). The confirmation before Suggest categories sends anything.
   - Sent for each service: its name and domain; "Show all 350"
   - Never sent: mail, subjects, counts, years, or any address
   - The estimate, billed to the Claude account; Cancel and Suggest categories
61. **gm-accounts-merged** (GM-43, GM-14, GM-15). Northbank, one row for two web addresses.
   - "From your mail" beside the Finance pill
   - Why it is on your list shows both domains
   - "One company" says why they are one row, with Split
62. **gm-accounts-scan** (GM-13). The scan tab at 48%.
   - Help: reads senders, recipients, and subjects; deleted mail cannot be found
   - A missed service can be added by name
   - Progress, messages read, services found, and Pause
   - Found so far, newest first: count, years, kinds, and category
   - One found because you wrote to them
   - Open checklist, which fills as the scan goes; Activity shows the scan
63. **gm-accounts-scan-none** (GM-13). The scan finished with no service found.
   - Help, then an empty Placeholder saying why, and that one can be added (39c)
64. **gm-accounts-scan-needs-archive** (GM-13). The scan tab with nothing brought in.
   - Help, then an empty Placeholder with Bring in a Takeout (39c)

## Guides

<table>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-find.png"><img src="guides/gm-guides-find.png" alt="gm-guides-find" width="100%"></a><br><b>65. gm-guides-find</b><br>GM-35, GM-36</td>
<td width="50%" valign="top"><a href="guides/gm-guides-find-none.png"><img src="guides/gm-guides-find-none.png" alt="gm-guides-find-none" width="100%"></a><br><b>66. gm-guides-find-none</b><br>GM-36</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-confirm.png"><img src="guides/gm-guides-confirm.png" alt="gm-guides-confirm" width="100%"></a><br><b>67. gm-guides-confirm</b><br>GM-37</td>
<td width="50%" valign="top"><a href="guides/gm-guides-run.png"><img src="guides/gm-guides-run.png" alt="gm-guides-run" width="100%"></a><br><b>68. gm-guides-run</b><br>GM-37</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-done.png"><img src="guides/gm-guides-done.png" alt="gm-guides-done" width="100%"></a><br><b>69. gm-guides-done</b><br>GM-37</td>
<td width="50%" valign="top"><a href="guides/gm-guides-cap.png"><img src="guides/gm-guides-cap.png" alt="gm-guides-cap" width="100%"></a><br><b>70. gm-guides-cap</b><br>GM-37</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-refused.png"><img src="guides/gm-guides-refused.png" alt="gm-guides-refused" width="100%"></a><br><b>71. gm-guides-refused</b><br>GM-37, APP-44</td>
<td width="50%" valign="top"><a href="guides/gm-guides-check.png"><img src="guides/gm-guides-check.png" alt="gm-guides-check" width="100%"></a><br><b>72. gm-guides-check</b><br>GM-39</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-review.png"><img src="guides/gm-guides-review.png" alt="gm-guides-review" width="100%"></a><br><b>73. gm-guides-review</b><br>GM-40</td>
<td width="50%" valign="top"><a href="guides/gm-guides-review-none.png"><img src="guides/gm-guides-review-none.png" alt="gm-guides-review-none" width="100%"></a><br><b>74. gm-guides-review-none</b><br>GM-40</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-discard.png"><img src="guides/gm-guides-discard.png" alt="gm-guides-discard" width="100%"></a><br><b>75. gm-guides-discard</b><br>GM-40</td>
<td width="50%" valign="top"><a href="guides/gm-guides-no-claude.png"><img src="guides/gm-guides-no-claude.png" alt="gm-guides-no-claude" width="100%"></a><br><b>76. gm-guides-no-claude</b><br>GM-35, APP-44</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-accounts-found.png"><img src="guides/gm-accounts-found.png" alt="gm-accounts-found" width="100%"></a><br><b>77. gm-accounts-found</b><br>GM-35, GM-38</td>
<td width="50%" valign="top"><a href="guides/gm-guides-edit.png"><img src="guides/gm-guides-edit.png" alt="gm-guides-edit" width="100%"></a><br><b>78. gm-guides-edit</b><br>GM-40, GM-31</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-ship.png"><img src="guides/gm-guides-ship.png" alt="gm-guides-ship" width="100%"></a><br><b>79. gm-guides-ship</b><br>GM-41</td>
<td width="50%" valign="top"><a href="guides/gm-guides-ship-panel.png"><img src="guides/gm-guides-ship-panel.png" alt="gm-guides-ship-panel" width="100%"></a><br><b>80. gm-guides-ship-panel</b><br>GM-41</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-shiplist.png"><img src="guides/gm-guides-shiplist.png" alt="gm-guides-shiplist" width="100%"></a><br><b>81. gm-guides-shiplist</b><br>GM-41</td>
<td width="50%" valign="top"><a href="guides/gm-guides-shiplist-none.png"><img src="guides/gm-guides-shiplist-none.png" alt="gm-guides-shiplist-none" width="100%"></a><br><b>82. gm-guides-shiplist-none</b><br>GM-41</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-guides-ship-many.png"><img src="guides/gm-guides-ship-many.png" alt="gm-guides-ship-many" width="100%"></a><br><b>83. gm-guides-ship-many</b><br>GM-41</td>
<td width="50%" valign="top"><a href="guides/gm-accounts-found-mine.png"><img src="guides/gm-accounts-found-mine.png" alt="gm-accounts-found-mine" width="100%"></a><br><b>84. gm-accounts-found-mine</b><br>GM-38, GM-31</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="guides/gm-accounts-flag.png"><img src="guides/gm-accounts-flag.png" alt="gm-accounts-flag" width="100%"></a><br><b>85. gm-accounts-flag</b><br>GM-39</td>
<td width="50%" valign="top"><a href="guides/gm-accounts-flagged.png"><img src="guides/gm-accounts-flagged.png" alt="gm-accounts-flagged" width="100%"></a><br><b>86. gm-accounts-flagged</b><br>GM-39</td>
</tr>
</table>

65. **gm-guides-find** (GM-35, GM-36). Find new after a first scan, AI on.
   - The Guides tab between Checklist and Tell your contacts, "38 to find"
   - Help: what is sent, Claude picks pages, and the cost
   - Find new, Check existing, and Review, with counts
   - Rows by category in the checklist's order
   - The top ticked up to the cap; a done service unticked
   - "+ Delete account" on one row
   - Ask for: Change email and Other emails ticked, Delete account not
   - Ticked count, estimate, cap, and Fetch
   - The lead says the highest scores are ticked, whatever their category
   - Unsorted open: Harbor Insurance ticked, for its claims team
   - Pactline unticked: "only mail you wrote, so not ticked first"
   - Rows name only their tasks and estimate, no category
66. **gm-guides-find-none** (GM-36). Find new with a search that matches nothing.
   - An empty Placeholder inside the list; the ticks and Fetch stay (39c)
67. **gm-guides-confirm** (GM-37). The fetch confirmation over the tab.
   - What is sent for each service, with Show all
   - What is never sent
   - The estimate, and Stop at with $5.00
   - The cap may be passed by one started service
   - Cancel and Fetch 12 guides
68. **gm-guides-run** (GM-37). A run at 5 of 12.
   - Progress, spend against the cap, and Stop
   - Each service's state, with its reason and cost
   - The status bar shows the run
69. **gm-guides-done** (GM-37). The run's summary: found, left out, and spent.
   - Review 9 guides, and Back to the list
   - Left out, with each reason; they stay in Find new, and nothing retries
70. **gm-guides-cap** (GM-37). A run that ended at the cap.
   - Stopped at the cap, with what was found and spent
   - The services not reached stay ticked in Find new
   - Left out, with each reason
71. **gm-guides-refused** (GM-37, APP-44). A run Claude stopped by refusing the account.
   - Run stopped, with Claude's words and no key
   - What was found and spent before it stopped
   - The rest stay ticked; Review, Open Settings, and Back
72. **gm-guides-check** (GM-39). Check existing: guides older than 12 months, or flagged.
   - Each row says which guide and why
   - A check costs less, and a match changes only the date
   - Check 4 guides
73. **gm-guides-review** (GM-40). Review: one row a service with guides not checked yet, by run.
   - Each row: a box that only ticks, the name, its tasks; no Open button
   - Ticks, Mark checked, Edit, and Discard
   - A row's warning, such as a task its sources did not cover
   - The open service: a tab per task found
   - Each tab: its mark and sources; no guide of ours to compare
74. **gm-guides-review-none** (GM-40). Review with nothing to check.
   - An empty Placeholder under the view switch (39c)
75. **gm-guides-discard** (GM-40). Discard over Review, for 3 ticked guides.
   - Which guides go, and that ours and the user's own stay
   - It cannot be undone; a new run costs again
   - Cancel and Discard 3 guides
76. **gm-guides-no-claude** (GM-35, APP-44). The Guides tab with AI on and Claude not connected.
   - Says so, with Open Settings
   - The services with no guide, with no ticks
77. **gm-accounts-found** (GM-35, GM-38). The checklist with Chase open on a guide found by a Find new run.
   - The nudge under progress: 29 have no guide, Find guides, Hide
   - The mark: found on a date, not checked yet, with Found and Ours
   - Mark checked, Edit, and Discard; ours was checked Nov 2025
   - The row says a newer guide was found
78. **gm-guides-edit** (GM-40, GM-31). Edit on 3 ticked guides: the editor on the first.
   - Editing 1 of 3, the service, its task, and when it was found
   - Saving makes it your own guide
   - Back, Stop editing, Skip, and Save and next
79. **gm-guides-ship** (GM-41). Add to shipped catalog, in a developer build.
   - The file path in the repository copy; nothing is committed
   - The file now and after, side by side
   - What is written and what never is
   - The found guides that stay on this computer
   - Cancel and Write chase.toml
80. **gm-guides-ship-panel** (GM-41). Add to shipped catalog for my own guide saved from the side panel (D-GM-160, D-GM-163).
   - Your own guide, from the side panel, edited since it was found
   - The file now and after, saved by you on the day of Save
   - What is written, and what never is
   - Cancel and Write spotify.toml
81. **gm-guides-shiplist** (GM-41). The Shipping list under Guides, in a developer build.
   - Ship · 5 beside Review, and the repository copy
   - Each service's tasks, with New file or Changed
   - Where its guide came from: a Guides run or the side panel
   - Its checked date, or the day a side-panel guide was saved
   - What stays on this computer, on its row
   - Services that still match ours, counted, with Show them
   - 4 ticked, Change folder, and Add 4 to shipped catalog
82. **gm-guides-shiplist-none** (GM-41). The shipping list with nothing that would change the copy.
   - An empty Placeholder inside the list; Add is off (39c)
83. **gm-guides-ship-many** (GM-41). The preview for several services.
   - How many files are written, where; nothing is committed
   - Each file as New, Changed, or Not written, with why
   - The open file now and after, side by side
   - What is written and what never is, and what stays here
   - Cancel and Write 3 files
84. **gm-accounts-found-mine** (GM-38, GM-31). Chase with the user's own guide and a found guide.
   - Mine, Ours, and Found, with Mine shown first
   - A line that a found guide is here, not checked yet
   - Use our guide; a hand-written guide has no sources
85. **gm-accounts-flag** (GM-39). Flag as wrong on a guide's sources line, with its dialog open.
   - An optional reason, kept on this computer and never sent
   - Cancel and Flag as wrong
86. **gm-accounts-flagged** (GM-39). A flagged guide on its task tab.
   - The mark with the reason, and Remove the flag
   - The row line says the guide is flagged

## Finish

<table>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish.png"><img src="finish/gm-finish.png" alt="gm-finish" width="100%"></a><br><b>87. gm-finish</b><br>GM-21, GM-22, GM-23</td>
<td width="50%" valign="top"><a href="finish/gm-confirm-retire.png"><img src="finish/gm-confirm-retire.png" alt="gm-confirm-retire" width="100%"></a><br><b>88. gm-confirm-retire</b><br>GM-23</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish-watch.png"><img src="finish/gm-finish-watch.png" alt="gm-finish-watch" width="100%"></a><br><b>89. gm-finish-watch</b><br>GM-21</td>
<td width="50%" valign="top"><a href="finish/gm-finish-watch-takeout.png"><img src="finish/gm-finish-watch-takeout.png" alt="gm-finish-watch-takeout" width="100%"></a><br><b>90. gm-finish-watch-takeout</b><br>GM-21</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish-backup.png"><img src="finish/gm-finish-backup.png" alt="gm-finish-backup" width="100%"></a><br><b>91. gm-finish-backup</b><br>GM-22</td>
<td width="50%" valign="top"><a href="finish/gm-confirm-skip-backup.png"><img src="finish/gm-confirm-skip-backup.png" alt="gm-confirm-skip-backup" width="100%"></a><br><b>92. gm-confirm-skip-backup</b><br>GM-22</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish-retire-waiting.png"><img src="finish/gm-finish-retire-waiting.png" alt="gm-finish-retire-waiting" width="100%"></a><br><b>93. gm-finish-retire-waiting</b><br>GM-22, GM-23</td>
<td width="50%" valign="top"><a href="finish/gm-finish-done.png"><img src="finish/gm-finish-done.png" alt="gm-finish-done" width="100%"></a><br><b>94. gm-finish-done</b><br>GM-21, GM-23</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="finish/gm-finish-failed.png"><img src="finish/gm-finish-failed.png" alt="gm-finish-failed" width="100%"></a><br><b>95. gm-finish-failed</b><br>GM-21</td>
<td width="50%" valign="top"><a href="finish/gm-finish-loading.png"><img src="finish/gm-finish-loading.png" alt="gm-finish-loading" width="100%"></a><br><b>96. gm-finish-loading</b><br>GM-21</td>
</tr>
</table>

87. **gm-finish** (GM-21, GM-22, GM-23). Retire open.
   - Takeout is done
   - Keep dormant (selected), or delete the mailbox
   - The watch step shows 2 new services to review
   - "About retiring Gmail" at the top
   - Signed out in a screen run (D-DS-036)
88. **gm-confirm-retire** (GM-23). Dialog over Finish.
   - What stays in the Google account, and what is kept
   - Keep Gmail dormant, or Continue to Google to delete there
   - The Finish page behind the dim shows the help strip
89. **gm-finish-watch** (GM-21). Chunk 17, Fastmail: Watch open.
   - Help: forwarded mail's senders are read at launch and while open
   - Nothing is added until accepted
   - The last check, with Check now
   - New services: sender, count, first date, kind; Dismiss or Add to Accounts
   - Added ones start To do; dismissed stay dismissed, with Show dismissed
   - Stop watching; watching goes on after finishing
90. **gm-finish-watch-takeout** (GM-21). Chunk 17, Proton: the new mailbox cannot be read.
   - A newer Takeout is read only for new senders
   - The Prepare archive and the move stay
   - Open Google Takeout, and choose a newer archive, with the last date
   - The proposals list is the same
91. **gm-finish-backup** (GM-22). Chunk 17: Backup open, not started.
   - Takeout is Google's whole account; the app's copy is mail, contacts, calendar
   - Open Takeout with every product ticked, and wait for Google's link
   - Keep the parts off this computer
   - What this plugin does not back up
   - Mark the backup done, or Skip; Retire waits for it
92. **gm-confirm-skip-backup** (GM-22). Dialog over Finish. The app's copy is not a full Google account archive. What is not saved without Takeout, and what is kept. Back to the backup, or Skip it.
93. **gm-finish-retire-waiting** (GM-22, GM-23). Chunk 17: Retire before the backup is done or skipped.
   - Retire waits for the backup, with Go to the backup
   - The still-to-do count with Go to Accounts
   - Both choices dimmed, and Finish disabled
   - Signed out in a screen run (D-DS-036)
94. **gm-finish-done** (GM-21, GM-23). Chunk 17: finished after Continue to Google, with a Done pill.
   - The deletion was started on Google's page on a date
   - The app cannot see whether Google finished it
   - The still-to-do count with Go to Accounts
   - Open Google's delete page again
   - Watch waits on a newer Takeout, so it says nothing of watching on
   - Signed out in a screen run (D-DS-036)
95. **gm-finish-failed** (GM-21). Finish when its state cannot be read.
   - A failed Placeholder: the reason, and Try again (39c)
96. **gm-finish-loading** (GM-21). Finish while its read runs (D-DS-191).
   - The loading Placeholder in the pane

## Assistant

<table>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-closed.png"><img src="assistant/gm-ai-closed.png" alt="gm-ai-closed" width="100%"></a><br><b>97. gm-ai-closed</b><br>APP-15</td>
<td width="50%" valign="top"><a href="assistant/gm-ai-panel.png"><img src="assistant/gm-ai-panel.png" alt="gm-ai-panel" width="100%"></a><br><b>98. gm-ai-panel</b><br>APP-15, APP-29, APP-31</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-loading.png"><img src="assistant/gm-ai-loading.png" alt="gm-ai-loading" width="100%"></a><br><b>99. gm-ai-loading</b><br>APP-15</td>
<td width="50%" valign="top"><a href="assistant/gm-ai-failed.png"><img src="assistant/gm-ai-failed.png" alt="gm-ai-failed" width="100%"></a><br><b>100. gm-ai-failed</b><br>APP-15</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-instructions.png"><img src="assistant/gm-ai-instructions.png" alt="gm-ai-instructions" width="100%"></a><br><b>101. gm-ai-instructions</b><br>APP-29, APP-31</td>
<td width="50%" valign="top"><a href="assistant/gm-ai-cloud.png"><img src="assistant/gm-ai-cloud.png" alt="gm-ai-cloud" width="100%"></a><br><b>102. gm-ai-cloud</b><br>APP-14, APP-31</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-no-model.png"><img src="assistant/gm-ai-no-model.png" alt="gm-ai-no-model" width="100%"></a><br><b>103. gm-ai-no-model</b><br>APP-13, APP-30</td>
<td width="50%" valign="top"><a href="assistant/gm-prepare-ai.png"><img src="assistant/gm-prepare-ai.png" alt="gm-prepare-ai" width="100%"></a><br><b>104. gm-prepare-ai</b><br>GM-05</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-accounts-ai.png"><img src="assistant/gm-accounts-ai.png" alt="gm-accounts-ai" width="100%"></a><br><b>105. gm-accounts-ai</b><br>GM-28, GM-29, APP-24</td>
<td width="50%" valign="top"><a href="assistant/gm-accounts-ai-find.png"><img src="assistant/gm-accounts-ai-find.png" alt="gm-accounts-ai-find" width="100%"></a><br><b>106. gm-accounts-ai-find</b><br>GM-29, APP-32</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-ai-tool-ask.png"><img src="assistant/gm-ai-tool-ask.png" alt="gm-ai-tool-ask" width="100%"></a><br><b>107. gm-ai-tool-ask</b><br>APP-33, GM-29</td>
<td width="50%" valign="top"><a href="assistant/gm-ai-reply.png"><img src="assistant/gm-ai-reply.png" alt="gm-ai-reply" width="100%"></a><br><b>108. gm-ai-reply</b><br>APP-29, GM-05</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-confirm-replace-guide.png"><img src="assistant/gm-confirm-replace-guide.png" alt="gm-confirm-replace-guide" width="100%"></a><br><b>109. gm-confirm-replace-guide</b><br>GM-29, GM-31</td>
<td width="50%" valign="top"><a href="assistant/gm-accounts-ai-why.png"><img src="assistant/gm-accounts-ai-why.png" alt="gm-accounts-ai-why" width="100%"></a><br><b>110. gm-accounts-ai-why</b><br>GM-28</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="assistant/gm-accounts-tell-ai.png"><img src="assistant/gm-accounts-tell-ai.png" alt="gm-accounts-tell-ai" width="100%"></a><br><b>111. gm-accounts-tell-ai</b><br>GM-30</td>
<td width="50%" valign="top"><a href="assistant/gm-accounts-tell-draft.png"><img src="assistant/gm-accounts-tell-draft.png" alt="gm-accounts-tell-draft" width="100%"></a><br><b>112. gm-accounts-tell-draft</b><br>GM-30</td>
</tr>
</table>

97. **gm-ai-closed** (APP-15). The assistant is on and the panel closed. The button sits in the window's top right corner, outlined.
98. **gm-ai-panel** (APP-15, APP-29, APP-31). The panel open, the button filled in the same corner.
   - The model list, where it runs, and "What this helper is told"
   - A conversation; the model runs on this computer
   - The recommendation card shows only before a model is picked (APP-30)
99. **gm-ai-loading** (APP-15). The assistant panel while its read runs (D-DS-191).
   - The loading Placeholder under the title
100. **gm-ai-failed** (APP-15). The panel could not be read (D-DS-191).
   - LoadFailed, with Try again
101. **gm-ai-instructions** (APP-29, APP-31). The plugin's instructions opened, read only. An Ollama model on another computer, so the chip and the footer say where text goes.
102. **gm-ai-cloud** (APP-14, APP-31). The model changed to a cloud one in the same chat.
   - The earlier reply stays on screen
   - A note: it is not sent, and the model starts from here
   - The foot names the address
103. **gm-ai-no-model** (APP-13, APP-30). No model yet. Says the helper cannot answer and the plugin still works, with the recommendation card and a pointer to Settings.
104. **gm-prepare-ai** (GM-05). The provider list with "Ask about these providers" above it.
   - The panel answers from the rows on screen
   - Suggested prompts: compare the first two, own domain, encryption
   - With one row, the compare prompt is left out
   - No Explain on the rows; the list and pick are unchanged
   - The help strip under the title, beside the panel
105. **gm-accounts-ai** (GM-28, GM-29, APP-24). `gm-accounts` with the panel open on a proposal.
   - A narrower detail stacks the facts, chips, and "Explain why it was flagged"
   - "Check for newer steps" on the Steps header
   - A fixed line says the user's tool was used
   - The proposal in the guide's own box, ending with its Sources
   - Whole addresses, host in bold; one outside the seen domains is marked
   - A link that is not https says Save leaves it out
   - "Save as my guide"; nothing on the left changes until then
   - The service name goes to the tool
   - The step help is hidden so the checklist fits
106. **gm-accounts-ai-find** (GM-29, APP-32). Chunk 20e: a service with no guide, with "Find a guide" beside "Write a guide".
   - No tool connected, so the panel says so
   - The proposal may be out of date
   - Find is for Change email, and Save stores it for that tab
107. **gm-ai-tool-ask** (APP-33, GM-29). Chunk 25: Find a guide, with Search the web on Ask each time.
   - The panel shows exactly what will be sent, and to which server
   - Send, and Not this time
108. **gm-ai-reply** (APP-29, GM-05). Chunk 20e. A compare reply laid out with a table, a heading, and a list, on the panel with no box.
109. **gm-confirm-replace-guide** (GM-29, GM-31). Save when the user already wrote a guide. Says what is deleted, and that our guide stays.
110. **gm-accounts-ai-why** (GM-28). Chunk 20d: `gm-accounts-ai` on "Explain why it was flagged".
   - The topic is this row, and the answer sits beside it
   - A fixed line: category and status are not changed
   - "Check for newer steps" arrives with GM-29 in 20e
111. **gm-accounts-tell-ai** (GM-30). Chunk 20d: `gm-accounts-tell` with AI on.
   - "Draft with the assistant" beside the Message label
   - A draft uses only the two addresses and this message
   - The line says where it runs, naming another computer if used
   - Signed out in a screen run (D-DS-036)
112. **gm-accounts-tell-draft** (GM-30). Chunk 20d: the draft in the message box.
   - "Back to the template" replaces the button
   - The assistant drafted it; check both addresses
   - Nothing is sent until the user confirms
   - Signed out in a screen run (D-DS-036)
