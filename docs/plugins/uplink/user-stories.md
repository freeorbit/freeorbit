# Uplink user stories

Stories for the plugin journey in [overview.md](overview.md). App shell behavior (install, pause, resume, settings) is in [the app stories](../../app/user-stories.md).

Every story in the phases and in the advanced options finishes with the AI assistant off and with no model downloaded. The last section is the optional assistant. Those stories name the path that already exists without them.

The overview and every step explain themselves in step help (APP-23), which the user can hide one step at a time. Each step story says what its help covers.

## Assess

### GM-01. Bring in a Takeout archive

As an everyday user, I want to bring in a Google Takeout archive I downloaded, so that the first look at my mailbox cannot change it.

Acceptance:

- The step says the archive is read-only, and names what will be read (messages enough to measure and to find services, contacts, calendars).
- I pick a local archive. The plugin shows the file name and size before it reads.
- A Takeout split into numbered parts is picked by any one part. The plugin finds the other parts beside it in the same folder, and says which part is missing (added 2026-11-06, E2E-047).
- I can forget the archive before any later phase. Forgetting removes the plugin's copy of the path and the summary, and leaves the file and Gmail unchanged.
- A failed or cancelled read leaves no checklist and no copied mail.
- The step's help says the archive is read-only, what will be read, and that the file and Gmail are not changed.
- The step finishes with AI off.

### GM-02. See the size of the job

As an everyday user, I want a summary before I commit, so that I know whether this is an afternoon or a month.

Acceptance:

- After the archive is read, I see mailbox size, contact count, calendar count, and an estimate of how many services look tied to the address.
- The summary says this is a snapshot. Mail that arrives after the export is not in it.
- The estimate is labeled as an estimate. I can continue or stop.
- Stopping here forgets the archive and deletes the plugin's copy of the summary if I ask it to (see APP-08).
- The step's help says the counts are a snapshot and the service count is an estimate.
- The step finishes with AI off.

## Choose a provider

### GM-03. See what each provider offers

As an everyday user, I want each provider's offerings in writing, so that I can compare them without answering questions first.

Acceptance:

- I see every provider in the current [landscape snapshot](../../research/landscape.md). The list is not a fixed set. A provider added later is another row with the same facts, and the way I read the list does not change.
- Each row states privacy, price, own domain, encryption, and storage. Price includes the free tier, and says when a custom domain or encryption needs a paid plan. There is no full price table.
- The date of the snapshot is shown. I am told to check prices on the provider's own site.
- Nothing is scored, sorted to match me, or hidden.
- The step's help says what each column means, and that nothing is scored or picked for me.
- The step finishes with AI off.

### GM-04. Pick a provider

As an everyday user, I want to choose the provider myself, so that the rest of the move follows the one I picked.

Acceptance:

- I pick one provider from the list in GM-03. The plugin does not pick for me.
- I can pick a different provider later. Mail already copied stays.
- Adding a provider to the snapshot does not change a pick I already made.
- The same help as GM-03 says I can change my pick later and copied mail stays.
- The step finishes with AI off.

### GM-05. Ask the assistant to compare providers (optional AI)

As an everyday user, I want to ask about the providers on screen, so that I can compare them in my own words.

Acceptance:

- This story applies only when AI is already on in app settings (APP-12).
- With AI off, GM-03 and GM-04 are the whole choice. Suggested prompts are absent. There is no Explain button and no locked control.
- With AI on, a few suggested prompts are shown. They cover comparing two of the providers on screen, a custom domain, and encryption. I can send one, or type my own question.
- The answer uses the providers on screen. It does not pick a provider, reorder the list, or hide a row.
- Turning AI off returns me to the same list and the same selection.
- The underlying step finishes with AI off.

## Set up the new account

### GM-06. Follow a guided setup

As an everyday user, I want step-by-step help creating the new mailbox, so that I know what to sign up for and when to come back.

Acceptance:

- The guide matches the provider I picked in GM-04, and tells me what the plugin cannot do for me (create the account, pay, pass their identity checks).
- I enter the new address when I have it. The plugin checks the address looks usable before later phases send or forward to it.
- I can pause during signup and resume on this step.
- The step's help says what I do on the provider's site, what the plugin cannot do for me, and when to come back.
- The step finishes with AI off.

## Move mail, contacts, and calendar

### GM-07. Move mail

As an everyday user, I want my existing mail copied to the new account, so that I do not lose history.

Acceptance:

- I can see which folders will be copied before it starts, and I can exclude a folder.
- Progress shows folder and overall progress, and survives pause and resume (APP-10, APP-11).
- A folder that fails is marked failed, and the folders that succeeded stay copied. I can retry the failed folder.
- The copy does not delete mail from Gmail.
- The step's help says Gmail is not changed, that I can leave the page while it copies, and that finished folders stay copied.
- For a provider the app cannot write to, such as Proton, the app saves my mail as one file, and I import it on the provider's own page, then say it is done (decided 2026-10-29, added 2026-11-09).
- The step finishes with AI off.

### GM-08. Move contacts

As an everyday user, I want my contacts copied, so that I can write to the same people from the new address.

Acceptance:

- I see the contact count before the copy.
- I can skip contacts entirely and still continue the journey.
- A failed copy is retryable and does not wipe contacts already copied.
- The step's help says how the contacts reach the new account, and that I can skip them.
- The step finishes with AI off.

### GM-09. Move calendar

As an everyday user, I want my calendars copied, so that future events are not stranded on the Google account.

Acceptance:

- I see the calendar count before the copy, and I can exclude a calendar.
- I can skip calendars entirely and still continue.
- A failed calendar is retryable. Gmail's copy of the calendar is not deleted.
- The step's help says how the calendars reach the new account, and that I can skip them.
- The step finishes with AI off.

### GM-10. Check the move

As an everyday user, I want a check that the copy landed, so that I am not guessing.

Acceptance:

- For mail, contacts, and calendars I chose to copy, I see a count on the Gmail side and a count on the new side, and a plain statement when they differ.
- A mismatch does not block me forever. I can retry, or acknowledge and continue.
- The step's help says what is counted on each side and why the counts can differ.
- After a file I imported at a provider the app cannot read, I type the count the provider shows, and the app compares it with the Gmail side (added 2026-11-09).
- The step finishes with AI off.

## Forwarding and filters

### GM-11. Forward new mail

As an everyday user, I want new Gmail to forward to my new address, so that I do not miss mail while I update services.

Acceptance:

- The steps walk me through adding the forwarding address and confirming it. The plugin says when Google will send a confirmation to the new address.
- I can choose to keep a copy in Gmail or not. The default is to keep a copy.
- I can turn forwarding off again from this phase.
- The step's help says that I turn forwarding on in Gmail myself, and what Google sends to the new address.
- When the app cannot see Gmail's settings, as with a Takeout archive, whether forwarding is on is my own mark, and the step says so (added 2026-11-09).
- The step finishes with AI off.

### GM-12. Review filters and labels

As an everyday user, I want to see the filters and labels on my Gmail, so that I know what I may want to recreate on the new account.

Acceptance:

- I get a list of filters and labels. Nothing is recreated automatically.
- I can mark a row "recreate myself" or "ignore". The marks are saved.
- The step's help says nothing is recreated for me, and what the two marks mean.
- The step finishes with AI off.

## Discover and categorize

### GM-13. Scan for services

As an everyday user, I want the plugin to read my mail for signs of an account, so that I do not build the list by hand.

Acceptance:

- The scan reads headers only. It uses who wrote, who I wrote to, the subject, the date, list headers, and Gmail's category labels. It does not read the message itself.
- One row is one organization. Subdomains of that organization are the same row. When a bulk platform sent the mail, the row is the organization the headers name, and the platform is not a row of its own.
- A row is created for a known kind of subject (sign-up, welcome, verify, password or security, receipt, invoice, statement, order, shipping, subscription), for list headers, for mail I sent to a domain that is not a personal mailbox, or for more than one message from the same organization.
- A single message from a person, with none of those, does not create a row. Mail I sent to a personal mailbox does not create a row.
- Each row on the scan list shows how many messages, the first and last year (changed 2026-11-06, E2E-045), which kinds were found, including that I wrote to them, and the category from GM-14. It does not show domains, addresses, subjects, or message bodies.
- I see progress, and I can pause. A partial scan keeps what it has already found.
- The scan does not send mail and does not change Gmail.
- The scan step explains what it reads, that mail I deleted cannot be found, and that I can add a service by name (GM-32). The explanation is on screen with AI off, and it is not the assistant.
- I can hide the explanation and bring it back. Hidden stays hidden after a restart, until I bring it back.
- The step finishes with AI off.

### GM-14. Categorize senders

As an everyday user, I want services grouped, so that I can work through them by kind instead of as one long list.

Acceptance:

- Each service is placed in one of: Finance, Shopping, Social, Work, Subscriptions, Newsletters, Government, Health, or Unsorted.
- A catalog hit on a domain or a service address names the service, attaches its guide (GM-16), and sets its category.
- If the catalog has no hit, a rule may only suggest a category from the kinds the scan already recorded. Statement or invoice maps to Finance. Receipt, order, or shipping maps to Shopping. Subscription maps to Subscriptions. List headers map to Newsletters.
- Sign-up, welcome, verify, password or security, mail I sent, and repetition do not assign a category on their own. Two kinds that point at different categories, or none of the kinds above, leave the service Unsorted.
- Social, Work, Government, and Health come from the catalog or from me, not from a kind rule. Domains are not a second list outside the catalog.
- I can move a service to another category. My move sticks across pause, resume, and a plugin update (APP-05). A newer catalog does not put it back.
- The checklist explains that a group is a place I can move a service out of. The explanation is on screen with AI off, and it is not the assistant.
- I can hide the explanation and bring it back. Hidden stays hidden after a restart, until I bring it back.
- The step finishes with AI off.

### GM-15. See a suggested order

As an everyday user, I want a suggested order, so that banks and government come before newsletters.

Acceptance:

- The suggestion orders services by importance, and says that it is a suggestion (changed 2026-11-07). Categories go by weight: Finance, Government, and Health ahead of Newsletters and Shopping. Within a category, the service I have the most mail from comes first. A service I added by name (GM-32) has no mail and comes last in its category.
- I can reorder, or ignore the suggestion and sort my own way.
- The same explanation as GM-14 says that the order is a suggestion I can change.
- The step finishes with AI off.

## Guided account updates

### GM-16. Open instructions for one service

As an everyday user, I want the guide for the service I am updating, so that I know where to change my email.

Acceptance:

- The checklist list shows the service name, the category, and the status (GM-17). It does not list domains or addresses.
- The open service shows the guide as four task tabs (APP-24, changed 2026-11-06): Change email, Other emails, Unsubscribe, and Delete account. Other emails is the addresses kept apart from the sign-in, such as for security codes, alerts, or billing.
- Each tab is a guide of its own. It shows sections, each with a heading and text. The guide may put one or more link buttons on a section, or none. Each button's label and address come from the guide. I can collapse a section. That collapse is forgotten when I leave the service.
- The suggested task's tab opens first and says it is suggested (GM-34). With no suggestion, Change email opens first, and no tab says it is suggested.
- A section I collapse stays collapsed when I switch tabs, until I leave the service.
- Our guide covers only the tasks that fit the service's category (changed 2026-11-07). Change email has full steps for every category but Newsletters. Other emails is one line with its link, for Finance, Government, Health, Work, Social, and Subscriptions. Delete account is never covered.
- When our guide does not cover a task, that tab says our sources do not cover it, with the service's help link where the guide has one.
- The Unsubscribe tab offers the unsubscribe link from the newest mail I have from that service that has one, and says that mail's date (changed 2026-11-07). A web page link comes first. An email address is offered only when the mail has no web page link, and opens a draft in my mail app for me to send. No other kind of link is offered. The link stays above any guide I wrote for that tab (GM-31).
- The unsubscribe link comes from my own archive, stays on this computer, and is never in an export (GM-27) or a hand-over (GM-33).
- The open service also shows how many messages, the earliest and latest date, and the kinds, on one line with the domains and service addresses actually seen in this archive. It does not list every address in the catalog, and it does not show subjects or message bodies.
- Each tab of a shipped guide lists the pages it came from and the date they were checked (APP-24). Every tab with steps has at least one.
- When we have no guide for the service, every tab says so. I can still mark a status (GM-17). It does not block the rest of the list. I can write my own for any tab (GM-31).
- Opening a link leaves the checklist where it was when I come back.
- A newer guide arrives when the plugin updates (APP-05). My status stays. On a tab where I wrote my own guide, mine stays, and a note says our guide was updated (GM-31).
- The step finishes with AI off.

### GM-34. See the suggested task

As an everyday user, I want to see what is usually worth doing with each service, so that I change the email at my bank and unsubscribe from a newsletter.

Acceptance:

- Each service has at most one suggested task: Change email or Unsubscribe. Other emails and Delete account are never suggested, because closing an account is my call.
- The shipped guide names the suggested task. Without one, or when it names a task that is never suggested, Newsletters and Shopping suggest Unsubscribe, Unsorted suggests nothing, and every other category suggests Change email.
- A newer guide from a plugin update can name another suggestion, and its suggestion is used.
- While a service is to do, its checklist row shows the suggestion as a short tag, such as "Unsubscribe suggested". A row with another status shows no tag. The open service opens that tab first and marks it suggested (GM-16).
- Moving a service to another category (GM-14) changes a suggestion that came from its category. A suggestion the guide names stays.
- The suggestion never sets a status. I mark what I did (GM-17).
- The checklist help says the suggestion is only a suggestion. It is on screen with AI off, and it is not the assistant.
- The step finishes with AI off.

### GM-17. Mark a status

As an everyday user, I want to record what I did with a service, so that I do not redo it or forget it.

Acceptance:

- The statuses are: to do, done, skipped, delete account instead, unsubscribe.
- Changing a status does not log into the service and does not send mail.
- The status survives pause, restart, and an app update (APP-20).
- The step finishes with AI off.

### GM-18. See checklist progress

As an everyday user, I want to see how much of the list is done, so that the remaining work is visible.

Acceptance:

- Progress counts to do, done, skipped, delete, and unsubscribe separately. A service I added counts like any other.
- I can filter the list to one status or one category. The category filter offers only categories that have services.
- A category with no services is not shown as a group.
- I can collapse a category group and open it again. A collapsed group still shows its name and how many of its services the filter shows.
- Next opens the next service in the list as it is filtered, and goes back to the first after the last. If that service is in a collapsed group, the group opens.
- The step finishes with AI off.

### GM-31. Write my own guide for a service

As an everyday user, I want to set my own guide for a service, so that it matches what I found and I can find that page again.

Acceptance:

- On any service, I can edit the guide on the tab on screen as sections (APP-24), including whether a section's text is a paragraph or steps and the link buttons on a section, or paste one note. There is no length limit.
- Each tab's guide is separate (changed 2026-11-06). Writing mine for Unsubscribe leaves the other tabs as they were. Save, Clear, Cancel, and "Use our guide" act on the tab on screen only.
- I can add a task of my own to a service, as a new tab after ours, with a name I give it and its own sections or note (added 2026-11-06). Blank characters at either end are dropped. An empty name, one that is only blank characters, or one a tab of that service already has, ignoring case, adds nothing. I can rename it, by the same rules, and remove it, which asks first. Our four tabs cannot be renamed or removed.
- A task I added is never suggested (GM-34), and a plugin update leaves it as it is.
- A link button's address is a web address. One typed without `https://` gets it in front. Any other kind, such as `mailto:`, says "Use a web address" under the field, and Save waits until it is fixed.
- Save drops blank sections and blank link buttons. If nothing is left, Save works like Clear. Cancel changes nothing.
- Sources saved from a proposal (GM-29) stay with my guide, labeled as the sources for the first version, because I may have edited the steps since. In the editor I can remove one. I cannot add one, and a guide I wrote by hand has none.
- Pasting a note replaces the sections. Going back to sections replaces the note. I do not keep both.
- When we have no guide, I add sections, a note, or neither. Clear removes whichever I wrote, and the service says we have no guide yet again.
- When we have a guide, my version is shown in its place and says it is mine. "Use our guide" goes back to the shipped sections and removes my version.
- My sections or my note stay on this machine. The app does not send them.
- They are still there after pause, restart, and an app update (APP-20).
- If a plugin update brings a newer guide for a tab where I wrote my own, mine stays. A note says our guide was updated, with View and Use our guide. View shows our guide in place of mine, read-only, with Back to yours. The note stays until I choose Use our guide or save mine. Cancel does not clear it.
- The step finishes with AI off.

### GM-32. Add a service the scan missed

As an everyday user, I want to add a service that has no mail left in the archive, so that a company I remember is still on the list.

Acceptance:

- I can add a service by name from the bottom of the checklist. The row says I added it.
- An empty name, or one that is only spaces, tabs, or other blank characters, adds nothing.
- If the name is already on the checklist, ignoring case and blank characters at either end, nothing is added. That service opens, and a line says it is already on my list.
- It starts as to do, in Unsorted, with no domains or addresses. The open service says there is no mail behind it. If the name matches a service we ship a guide for, ignoring case, that guide is shown. I can move it (GM-14), mark a status (GM-17), and write a guide for it (GM-31).
- Remove deletes a service I added. It asks first, and says that its status and any guide I wrote go with it. A service the scan found has no Remove.
- It is still there after pause, restart, and an app update (APP-20).
- The step finishes with AI off.

## Notify contacts

### GM-19. Choose who to tell

As an everyday user, I want to pick which contacts hear that I moved, so that I do not mail my whole address book.

Acceptance:

- The list comes from the contacts I copied, or from Gmail contacts if I skipped the copy. I can select none.
- Selecting none is a valid way to finish the phase.
- The tab's help says who can be told, and that nothing is sent until I confirm.
- The step finishes with AI off.

### GM-20. Edit the message and send

As an everyday user, I want a message I can edit, sent from the new address, so that people learn the new address in my words.

Acceptance:

- A template is filled with my old address and my new address. I can edit the subject and the body before anything is sent.
- Nothing is sent until I confirm, and the confirmation shows the recipient count.
- A contact with more than one email is told at one: the one the contact card marks preferred, otherwise the first (added 2026-11-06, E2E-051).
- A send failure tells me which recipients failed and lets me retry those. Successful sends stay sent.
- Where the plugin cannot send from my new provider, it gives me the addresses and the message to copy into a new message there, and records who I said I told.
- The step finishes with AI off. The template does not require AI to exist or to be edited.

## Monitor stragglers

### GM-21. Add services the snapshot missed

As an everyday user, I want mail that arrives after the Takeout export to suggest new checklist rows, so that a service I missed is not invisible.

Acceptance:

- This phase watches the new mailbox. The archive cannot show mail that arrives later. Forwarded mail can propose a service that is not already on the checklist.
- Where the new mailbox cannot be read, the step says a newer Takeout archive can be brought in to look for new senders.
- A proposal is not added until I accept it. I can dismiss it.
- Accepting it uses the same statuses as GM-17.
- I can leave this phase and come back. Dismissed proposals stay dismissed.
- A newer Takeout brought in here is read only to look for new senders. It does not replace the archive from Prepare, and it does not clear the move.
- Watching goes on after the journey is finished, until I stop it on this step.
- The step's help says what is watched, and that nothing is added until I accept it.
- The step finishes with AI off.

## Retire Gmail

### GM-22. Take a final backup

As an everyday user, I want a final Google Takeout backup before I retire the account, so that I still have a copy Google produced.

Acceptance:

- The plugin walks me through starting Takeout and tells me what this plugin does not back up on its own (Drive, Photos, and the rest).
- I can mark the backup done, or explicitly skip it. Skip requires a confirmation that says the plugin's copied mail is not a full Google account archive.
- The step's help says what a Takeout backup covers, and what the plugin's copy does not.
- The step finishes with AI off.

### GM-23. Keep Gmail dormant or delete it

As an everyday user, I want a deliberate last step, so that I do not delete Gmail by accident.

Acceptance:

- The choices are: keep Gmail dormant (forwarding can stay on), or delete the mailbox.
- Delete warns that the Google account may still hold Drive, Photos, purchases, and Android sign-in, and that this plugin does not remove those.
- Nothing is deleted until I confirm with the consequence on screen. I can stop and stay dormant.
- Before I choose, the step says how many services are still to do in Accounts, with a link there.
- The journey can be marked finished from either choice.
- Continuing to Google's delete page marks the journey finished, and says the deletion was started on Google.
- The step's help says what each choice keeps, and that nothing is deleted until I confirm.
- The step finishes with AI off.

## Advanced options

Always shown, where each one belongs, with an Advanced tag so the everyday user can pass it by (APP-19, changed 2026-10-30). Each one still finishes with AI off.

### GM-24. Use my own domain

As a power user, I want the new address to be on a domain I control, so that the rest of the journey uses that address.

Acceptance:

- Setup (GM-06) accepts an address on any domain. The step also explains using a domain I control, in a note with the Advanced tag.
- The plugin does not register the domain or edit DNS for me. It tells me that those happen at the registrar and the provider.
- The step finishes with AI off.

### GM-25. Import a Takeout mbox

Removed 2026-10-28. Merged into GM-01. The everyday path is the Takeout archive, and a bare mbox is not a separate door.

### GM-26. Connect with IMAP and an app password

As a power user, I want to connect with IMAP and an app password, so that I can use the path that fits my account.

Acceptance:

- Prepare's first step, "Bring in your mail", offers IMAP alongside the Takeout archive (GM-01), with the Advanced tag.
- Before it connects, the step names the server it will connect to (`imap.gmail.com`) and says the connection is read-only. Nothing in Gmail is changed, moved, or deleted.
- A refused password says so, with an example of the app-password shape, and does not use the danger color.
- Once connected, the step shows the folders and their message counts, read live. The size of the job (GM-02), the scan (GM-13), and the mail copy to the new provider (GM-07) read from this connection in place of an archive.
- Contacts and calendars are not in IMAP. The Move steps for them say they need a Takeout archive, and they can be skipped.
- The app password is not shown again after it is saved, and it is not written into a checklist export (GM-27) or a backup in plain text (APP-21).
- I can disconnect. Disconnecting forgets the app password and keeps what was already scanned or copied.
- The step finishes with AI off.

### GM-27. Export the checklist

As a power user, I want to export the checklist, so that I can keep a copy outside the app.

Acceptance:

- Export is at the end of the checklist's tabs, for everyone, with no Advanced tag (2026-10-30). It always writes the whole checklist, whatever the list is filtered to.
- In the save dialog I choose a Markdown file, which reads well as text, or a CSV file, for a spreadsheet.
- Export writes a file I choose, containing service, category, status, the suggested task (GM-34), and for each task whether a shipped guide existed, or that our sources do not cover it. Where I wrote my own guide for a task, or added a task (GM-31), it contains my sections or my pasted note and its sources for that task, and says they are mine. It does not say whether our guide was updated. It does not contain the address list. A service I added by name (GM-32) is included and says I added it. It does not contain message bodies or the app password.
- Export works with AI off, including if I never turned AI on.
- The step finishes with AI off.

### GM-33. Send my services to Downlink

As an everyday user, I want to send the services on my checklist to Downlink, so that I can ask them what they hold about me without typing them again.

Acceptance:

- Send to Downlink sits beside Export (GM-27). It is shown only when Downlink is installed and on.
- It goes through the app's hand-over (APP-37). I see each service with its name and domains, and I can leave any out. Services marked skipped are left out unless I tick them.
- Nothing else is sent: no mail, status, category, guide, or address.
- Sending does not change my checklist. I can send again later, and Downlink adds only the new services (DR-05).
- The step finishes with AI off.

## Optional AI assistant

These three stories do nothing unless AI is on. The journey from GM-01 through GM-27, and GM-31 and GM-32, does not need them.

### GM-28. Ask why a sender was flagged

As an everyday user, I want to ask why a sender is on the list, so that I can decide whether the category is right.

Acceptance:

- With AI off, the row already shows the category and the kinds of mail that matched (GM-13), which is enough to recategorize (GM-14).
- With AI on, I can ask about the current row. The answer sits next to the step's explanation and does not replace it. The answer does not change the category unless I move it myself.
- Turning AI off leaves the row and my status intact.
- The underlying step finishes with AI off.

### GM-29. Ask how to change the email on a service

As an everyday user, I want a guide I can ask for when ours is missing or stale, so that I can save the steps and edit them.

Acceptance:

- With AI off, GM-16 is the guide: the shipped sections, or an honest gap when we have none. My own guide (GM-31) is shown where I wrote one.
- With AI on, I can ask in the side panel. If no guide is on screen, I can ask it to find one. If a guide is on screen, I can ask it to check for newer steps. The reply is a structured proposal in the panel. It does not replace the guide on screen.
- Finding or checking steps can use two tools, Search the web and Read a web page, on a server I connected (APP-32), as I allowed for this plugin (APP-33). The search sends the service name and words of ours. Up to 3 https addresses from its results are then read. With neither allowed, or none connected, the panel says so, and the answer can only come from what the model already knows, marked as possibly out of date. With only Search the web allowed, the answer rests on the results, and the panel says no page was read. With only Read a web page allowed, the panel says it needs the search.
- Only the Find and Check buttons call a tool or make a proposal. A question I type about a proposal is ordinary chat.
- Find and Check are for the task on the tab on screen (changed 2026-11-06), including a task I added. The search then also sends that task's name. The proposal names that task, and Save stores it as my guide for that tab only.
- A link in a proposal shows its whole address, and it does not open from the panel. The app marks an address whose site is not one from my mail, when the service has any. Another address on the same site is not marked.
- Save leaves out a link that is not https, and the panel says so before I save.
- A reply whose steps are broken, such as punctuation alone or stray code, offers no Save, and the panel says it could not use the answer.
- A proposal lists its sources, each with its whole address, and they do not open from the panel. The app marks one as it marks a link. A source shows only if it is https and its page was read through a connected tool. With no tool, a proposal has no sources.
- The prompt is the service name, its domains, and the name of the task on the tab on screen. It does not include mail, subjects, bodies, or addresses.
- Save stores the proposal and its sources as my guide (GM-31). If I already wrote one, Save asks, then replaces it. The shipped guide is unchanged. "Use our guide" still returns to the shipped sections.
- The proposal does not mark the row done.
- Turning AI off leaves the shipped guide, my own guide, and the status intact.
- The underlying step finishes with AI off.

### GM-30. Draft the notification

As an everyday user, I want a first draft of the "I have moved" note, so that I can start from something other than a blank template.

Acceptance:

- With AI off, GM-20 still provides an editable template with both addresses filled in.
- With AI on, a draft replaces the template body only after I ask for it. I can discard the draft and return to the template.
- Nothing is sent until the same confirmation as GM-20.
- Turning AI off keeps whichever body I last edited.
- The underlying step finishes with AI off.
