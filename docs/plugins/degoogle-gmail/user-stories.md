# De-Google Gmail user stories

Stories for the plugin journey in [overview.md](overview.md). App shell behavior (install, pause, resume, settings) is in [the app stories](../../app/user-stories.md).

Every story in the phases and in advanced mode finishes with the AI assistant off and with no model downloaded. The last section is the optional assistant. Those stories name the path that already exists without them.

## Assess

### GM-01. Bring in a Takeout archive

As an everyday user, I want to bring in a Google Takeout archive I downloaded, so that the first look at my mailbox cannot change it.

Acceptance:

- The step says the archive is read-only, and names what will be read (messages enough to measure and to find services, contacts, calendars).
- I pick a local archive. The plugin shows the file name and size before it reads.
- I can forget the archive before any later phase. Forgetting removes the plugin's copy of the path and the summary, and leaves the file and Gmail unchanged.
- A failed or cancelled read leaves no checklist and no copied mail.
- The step finishes with AI off.

### GM-02. See the size of the job

As an everyday user, I want a summary before I commit, so that I know whether this is an afternoon or a month.

Acceptance:

- After the archive is read, I see mailbox size, contact count, calendar count, and an estimate of how many services look tied to the address.
- The summary says this is a snapshot. Mail that arrives after the export is not in it.
- The estimate is labeled as an estimate. I can continue or stop.
- Stopping here forgets the archive and deletes the plugin's copy of the summary if I ask it to (see APP-08).
- The step finishes with AI off.

## Choose a provider

### GM-03. See what each provider offers

As an everyday user, I want each provider's offerings in writing, so that I can compare them without answering questions first.

Acceptance:

- I see every provider in the current [landscape snapshot](../../research/landscape.md). The list is not a fixed set. A provider added later is another row with the same facts, and the way I read the list does not change.
- Each row states privacy, price, own domain, encryption, and storage. Price includes the free tier, and says when a custom domain or encryption needs a paid plan. There is no full price table.
- The date of the snapshot is shown. I am told to check prices on the provider's own site.
- Nothing is scored, sorted to match me, or hidden.
- The step finishes with AI off.

### GM-04. Pick a provider

As an everyday user, I want to choose the provider myself, so that the rest of the move follows the one I picked.

Acceptance:

- I pick one provider from the list in GM-03. The plugin does not pick for me.
- I can pick a different provider later. Mail already copied stays.
- Adding a provider to the snapshot does not change a pick I already made.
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
- The step finishes with AI off.

## Move mail, contacts, and calendar

### GM-07. Move mail

As an everyday user, I want my existing mail copied to the new account, so that I do not lose history.

Acceptance:

- I can see which folders will be copied before it starts, and I can exclude a folder.
- Progress shows folder and overall progress, and survives pause and resume (APP-10, APP-11).
- A folder that fails is marked failed, and the folders that succeeded stay copied. I can retry the failed folder.
- The copy does not delete mail from Gmail.
- The step finishes with AI off.

### GM-08. Move contacts

As an everyday user, I want my contacts copied, so that I can write to the same people from the new address.

Acceptance:

- I see the contact count before the copy.
- I can skip contacts entirely and still continue the journey.
- A failed copy is retryable and does not wipe contacts already copied.
- The step finishes with AI off.

### GM-09. Move calendar

As an everyday user, I want my calendars copied, so that future events are not stranded on the Google account.

Acceptance:

- I see the calendar count before the copy, and I can exclude a calendar.
- I can skip calendars entirely and still continue.
- A failed calendar is retryable. Gmail's copy of the calendar is not deleted.
- The step finishes with AI off.

### GM-10. Check the move

As an everyday user, I want a check that the copy landed, so that I am not guessing.

Acceptance:

- For mail, contacts, and calendars I chose to copy, I see a count on the Gmail side and a count on the new side, and a plain statement when they differ.
- A mismatch does not block me forever. I can retry, or acknowledge and continue.
- The step finishes with AI off.

## Forwarding and filters

### GM-11. Forward new mail

As an everyday user, I want new Gmail to forward to my new address, so that I do not miss mail while I update services.

Acceptance:

- The steps walk me through adding the forwarding address and confirming it. The plugin says when Google will send a confirmation to the new address.
- I can choose to keep a copy in Gmail or not. The default is to keep a copy.
- I can turn forwarding off again from this phase.
- The step finishes with AI off.

### GM-12. Review filters and labels

As an everyday user, I want to see the filters and labels on my Gmail, so that I know what I may want to recreate on the new account.

Acceptance:

- I get a list of filters and labels. Nothing is recreated automatically.
- I can mark a row "recreate myself" or "ignore". The marks are saved.
- The step finishes with AI off.

## Discover and categorize

### GM-13. Scan for services

As an everyday user, I want the plugin to read my mail for signs of an account, so that I do not build the list by hand.

Acceptance:

- The scan looks for sign-up, welcome, receipt, and newsletter mail.
- I see progress, and I can pause. A partial scan keeps what it has already found.
- The scan does not send mail and does not change Gmail.
- The step finishes with AI off.

### GM-14. Categorize senders

As an everyday user, I want services grouped, so that I can work through them by kind instead of as one long list.

Acceptance:

- Each service is placed in one of: Finance, Shopping, Social, Work, Subscriptions, Newsletters, Government, Health, or Unsorted.
- I can move a service to another category. My move sticks across pause and resume.
- The step finishes with AI off.

### GM-15. See a suggested order

As an everyday user, I want a suggested order, so that banks and government come before newsletters.

Acceptance:

- The suggestion ranks Finance, Government, and Health ahead of Newsletters and Shopping, and says that it is a suggestion.
- I can reorder, or ignore the suggestion and sort my own way.
- The step finishes with AI off.

## Guided account updates

### GM-16. Open instructions for one service

As an everyday user, I want a link and short instructions for the service I am updating, so that I know where to change my email.

Acceptance:

- Each checklist row shows the service name, the category, a link when we have one, and short instructions.
- If we have no link or no instructions, the row says so and still lets me mark a status (GM-17). It does not block the rest of the list.
- Opening the link leaves the checklist where it was when I come back.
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

- Progress counts to do, done, skipped, delete, and unsubscribe separately.
- I can filter the list to one status or one category.
- The step finishes with AI off.

## Notify contacts

### GM-19. Choose who to tell

As an everyday user, I want to pick which contacts hear that I moved, so that I do not mail my whole address book.

Acceptance:

- The list comes from the contacts I copied, or from Gmail contacts if I skipped the copy. I can select none.
- Selecting none is a valid way to finish the phase.
- The step finishes with AI off.

### GM-20. Edit the message and send

As an everyday user, I want a message I can edit, sent from the new address, so that people learn the new address in my words.

Acceptance:

- A template is filled with my old address and my new address. I can edit the subject and the body before anything is sent.
- Nothing is sent until I confirm, and the confirmation shows the recipient count.
- A send failure tells me which recipients failed and lets me retry those. Successful sends stay sent.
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
- The step finishes with AI off.

## Retire Gmail

### GM-22. Take a final backup

As an everyday user, I want a final Google Takeout backup before I retire the account, so that I still have a copy Google produced.

Acceptance:

- The plugin walks me through starting Takeout and tells me what this plugin does not back up on its own (Drive, Photos, and the rest).
- I can mark the backup done, or explicitly skip it. Skip requires a confirmation that says the plugin's copied mail is not a full Google account archive.
- The step finishes with AI off.

### GM-23. Keep Gmail dormant or delete it

As an everyday user, I want a deliberate last step, so that I do not delete Gmail by accident.

Acceptance:

- The choices are: keep Gmail dormant (forwarding can stay on), or delete the mailbox.
- Delete warns that the Google account may still hold Drive, Photos, purchases, and Android sign-in, and that this plugin does not remove those.
- Nothing is deleted until I confirm with the consequence on screen. I can stop and stay dormant.
- The journey can be marked finished from either choice.
- The step finishes with AI off.

## Advanced mode

Shown only when advanced mode is on (APP-19). Each one still finishes with AI off.

### GM-24. Use my own domain

As a power user, I want the new address to be on a domain I control, so that the rest of the journey uses that address.

Acceptance:

- I can enter a custom-domain address during setup (GM-06) when advanced mode is on.
- The plugin does not register the domain or edit DNS for me. It tells me that those happen at the registrar and the provider.
- The step finishes with AI off.

### GM-25. Import a Takeout mbox

Removed 2026-10-28. Merged into GM-01. The everyday path is the Takeout archive, and a bare mbox is not a separate door.

### GM-26. Connect with IMAP and an app password

As a power user, I want to connect with IMAP and an app password, so that I can use the path that fits my account.

Acceptance:

- Advanced mode offers IMAP alongside the Takeout archive (GM-01).
- The app password is not shown again after it is saved, and it is not written into a checklist export (GM-27) or a backup in plain text (APP-21).
- I can forget the app password and disconnect.
- The step finishes with AI off.

### GM-27. Export the checklist

As a power user, I want to export the checklist, so that I can keep a copy outside the app.

Acceptance:

- Export writes a file I choose, containing service, category, status, and whether instructions existed. It does not contain message bodies or the app password.
- Export works with AI off, including if I never turned AI on.
- The step finishes with AI off.

## Optional AI assistant

These three stories do nothing unless AI is on. The journey from GM-01 through GM-27 does not need them.

### GM-28. Ask why a sender was flagged

As an everyday user, I want to ask why a sender is on the list, so that I can decide whether the category is right.

Acceptance:

- With AI off, the row already shows the category and the kind of mail that matched (sign-up, receipt, newsletter), which is enough to recategorize (GM-14).
- With AI on, I can ask about the current row. The answer does not change the category unless I move it myself.
- Turning AI off leaves the row and my status intact.
- The underlying step finishes with AI off.

### GM-29. Ask how to change the email on a service

As an everyday user, I want a clearer explanation for the service I have open, so that a confusing settings page is easier.

Acceptance:

- With AI off, GM-16 is the guide: the link and the short instructions, or an honest gap when we have neither.
- With AI on, the explanation sits next to those instructions and does not mark the row done.
- Turning AI off leaves the instructions and the status intact.
- The underlying step finishes with AI off.

### GM-30. Draft the notification

As an everyday user, I want a first draft of the "I have moved" note, so that I can start from something other than a blank template.

Acceptance:

- With AI off, GM-20 still provides an editable template with both addresses filled in.
- With AI on, a draft replaces the template body only after I ask for it. I can discard the draft and return to the template.
- Nothing is sent until the same confirmation as GM-20.
- Turning AI off keeps whichever body I last edited.
- The underlying step finishes with AI off.
