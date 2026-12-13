# Uplink user stories

Stories for the plugin journey in [overview.md](overview.md). App shell behavior (install, pause, resume, settings) is in [the app stories](../../app/user-stories.md).

Every story in the phases and in the advanced options finishes with the AI assistant off and with no model downloaded. The last section is the optional assistant. Those stories name the path that already exists without them.

The overview and every step explain themselves in step help (APP-23), which the user can hide one step at a time. Each step story says what its help covers.

## Assess

### GM-01. Bring in a Takeout archive

As an everyday user, I want to bring in a Google Takeout archive I downloaded, so that the first look at my mailbox cannot change it.

Acceptance:

- The step says the archive is read-only, and names what will be read (messages enough to measure and to find services, contacts, calendars).
- I choose the archive's files myself, several at once, and can add more or remove any before the read. Each file shows its name, size, and what it holds (mail, contacts, calendars) before anything is read.
- When other files from the same export sit beside a chosen one, the plugin offers them, and adds them only when I say. Risk: high (outside input)
- I can forget the archive before any later phase. Forgetting removes the plugin's copy of the paths and the summary, and leaves the files and Gmail unchanged. Risk: high (privacy)
- A failed or cancelled read leaves no checklist and no copied mail. Risk: high (outside input)
- The step's help says the archive is read-only, what will be read, and that the files and Gmail are not changed.
- The step finishes with AI off.
- A numbered part left out of a set is named before the read, and I can read anyway. A missing last part cannot be seen, so the summary names the files it read.
- A Takeout with no Mail folder gives a summary with zero mail that says mail is missing; only a file that is not a Takeout fails. Risk: high (outside input)
- A read cut short by quitting opens paused, with Resume and no archive name.
- Past a kind's limit (entries, paths, contacts, filters), the archive could not be read, with that reason. Risk: high (outside input)
- Mail comes from one source: connecting Gmail forgets the Takeout's mail, and a Takeout then adds only contacts, calendars, and filters.
- If a chosen file is moved or deleted, the step names it and offers to choose it again or forget the archive.
- Files may come from different exports, but mail from only one: a second file with mail from another export is refused. Risk: high (outside input)
- After the read I can add more files, and only the new ones are read; a missing part of the export already read joins this way. A new file with mail from another export asks to replace the mail and reads every file again, until Accounts' scan has run; after it, only files without mail are added. Replaced mail's file paths and summary are forgotten at once. A file is removed only by forgetting the archive.
- If reading new mail in place of the old fails or is cancelled, the mail and checklist from before stay as they were. Risk: high (loss)

### GM-02. See the size of the job

As an everyday user, I want a summary before I commit, so that I know whether this is an afternoon or a month.

Acceptance:

- After the archive is read, I see mailbox size, contact count, calendar count, and an estimate of how many services look tied to the address.
- The summary says this is a snapshot. Mail that arrives after the export is not in it.
- The estimate is labeled as an estimate. I can continue or stop.
- Stopping here forgets the archive and deletes the plugin's copy of the summary if I ask it to (see APP-08).
- The step's help says the counts are a snapshot and the service count is an estimate.
- The step finishes with AI off.
- The size is a message count and bytes, Spam, Trash, and Drafts included. The service estimate counts sender domains, so it may differ from the scan's rows.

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
- A provider snapshot missing one of its five facts fails the build, so the list never shows a gap or breaks.

### GM-04. Pick a provider

As an everyday user, I want to choose the provider myself, so that the rest of the move follows the one I picked.

Acceptance:

- I pick one provider from the list in GM-03. The plugin does not pick for me.
- I can pick a different provider later. Mail already copied stays.
- Adding a provider to the snapshot does not change a pick I already made.
- The same help as GM-03 says I can change my pick later and copied mail stays.
- The step finishes with AI off.
- If a later snapshot drops my provider, the pick reads as none and Set up asks me to pick again.
- Mail imported or copied before a re-pick stays where it went, and Move notes it, such as "Copied to Fastmail".
- The new address is kept when the pick changes or drops, and shows again on the next pick.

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
- I enter the new address when I have it. The plugin checks the address looks usable before later phases send or forward to it. Risk: high (outside input)
- I can pause during signup and resume on this step.
- The step's help says what I do on the provider's site, what the plugin cannot do for me, and when to come back.
- The step finishes with AI off.
- The address check trims edge blanks and refuses inner spaces, a Unicode IDN domain, RFC 5321 lengths, the old address, gmail.com, and IP or local domains. Risk: high (outside input)
- The address must be ASCII; edge blanks of any kind are trimmed; googlemail.com is refused like gmail.com. Risk: high (outside input)
- The new address's domain is stored in lower case; the part before @ as typed.

## Move mail, contacts, and calendar

### GM-07. Move mail

As an everyday user, I want my existing mail copied to the new account, so that I do not lose history.

Acceptance:

- I can see which folders will be copied before it starts, and I can exclude a folder.
- Progress shows folder and overall progress, and survives pause and resume (APP-10, APP-11).
- A folder that fails is marked failed, and the folders that succeeded stay copied. I can retry the failed folder. Risk: high (outside input)
- The copy does not delete mail from Gmail. Risk: high (irreversible)
- The step's help says Gmail is not changed, that I can leave the page while it copies, and that finished folders stay copied.
- For a provider the app cannot write to, such as Proton, the app saves my mail as one file, and I import it on the provider's own page, then say it is done.
- The step finishes with AI off.
- Fastmail, Zoho, and Mailfence take an IMAP copy; Proton and Tuta get the mail as one saved file, wherever I save it, even from a split archive.
- A message in two folders is copied to each; a retry copies only what is missing; a message over 64 MiB, or one the server refuses, counts as turned away. Risk: high (outside input)
- A turned-away message is tried again on retry, and its folder shows Copied with a turned-away note; the saved file has no size limit.
- A save that fails partway, as on a full disk, removes its partial file. Risk: high (outside input)
- While mail copies, the count and its bar move at least every half second, and the status bar's running icon turns, so a slow server never looks stuck.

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
- Every calendar the Takeout holds moves, subscribed and birthdays too, all ticked.

### GM-10. Check the move

As an everyday user, I want a check that the copy landed, so that I am not guessing.

Acceptance:

- For mail, contacts, and calendars I chose to copy, I see a count on the Gmail side and a count on the new side, and a plain statement when they differ.
- A mismatch does not block me forever. I can retry, or acknowledge and continue.
- The step's help says what is counted on each side and why the counts can differ.
- After a file I imported at a provider the app cannot read, I type the count the provider shows, and the app compares it with the Gmail side.
- The step finishes with AI off.
- Contacts and calendars are checked against the counts I type, as for a mail file.

## Forwarding and filters

### GM-11. Forward new mail

As an everyday user, I want new Gmail to forward to my new address, so that I do not miss mail while I update services.

Acceptance:

- The steps walk me through adding the forwarding address and confirming it. The plugin says when Google will send a confirmation to the new address.
- I can choose to keep a copy in Gmail or not. The default is to keep a copy.
- I can turn forwarding off again from this phase.
- The step's help says that I turn forwarding on in Gmail myself, and what Google sends to the new address.
- When the app cannot see Gmail's settings, as with a Takeout archive, whether forwarding is on is my own mark, and the step says so.
- The step finishes with AI off.
- Forwarding is always my own mark: the app cannot see Gmail's setting, and does not read Google's confirmation mail.

### GM-12. Review filters and labels

As an everyday user, I want to see the filters and labels on my Gmail, so that I know what I may want to recreate on the new account.

Acceptance:

- I get a list of filters and labels. Nothing is recreated automatically.
- I can mark a row "recreate myself" or "ignore". The marks are saved.
- The step's help says nothing is recreated for me, and what the two marks mean.
- The step finishes with AI off.
- The list shows my labels only; a label that only a filter names is no row; a filter that forwards says so in its row.
- On the IMAP door, the step says filters come with a Takeout archive.

## Discover and categorize

### GM-13. Scan for services

As an everyday user, I want the plugin to read my mail for signs of an account, so that I do not build the list by hand.

Acceptance:

- The scan reads headers only. It uses who wrote, who I wrote to, the subject, the date, and list headers. Gmail's category labels feed nothing. It does not read the message itself. Risk: high (privacy)
- One row is one organization. Subdomains of that organization are the same row. When a bulk platform sent the mail, the row is the organization the headers name, and the platform is not a row of its own.
- A row is created for a known kind of subject (sign-up, welcome, verify, password or security, receipt, invoice, statement, order, shipping, subscription), for list headers, for mail I sent to a domain that is not a personal mailbox, or for more than one message from the same organization.
- A single message from a person, with none of those, does not create a row. Mail I sent to a personal mailbox does not create a row.
- Each row on the scan list shows how many messages, the first and last year, which kinds were found, including that I wrote to them, and the category from GM-14. It does not show domains, addresses, subjects, or message bodies. Risk: high (privacy)
- I see progress, and I can pause. A partial scan keeps what it has already found.
- The scan does not send mail and does not change Gmail. Risk: high (irreversible)
- The scan step explains what it reads, that mail I deleted cannot be found, and that I can add a service by name (GM-32). The explanation is on screen with AI off, and it is not the assistant.
- I can hide the explanation and bring it back. Hidden stays hidden after a restart, until I bring it back.
- The step finishes with AI off.
- Kind words are recognized in English. A personal mailbox is a sender on a fixed list of free-mail hosts. Mail that names only a bulk platform makes no row.
- A message with no, a bad, or a future Date still counts to its row, and adds no year. Risk: high (outside input)
- A Date of 1 January 1970 is a real date and adds 1970. A Date after today in my zone adds no year.
- A mail with no From counts to its Reply-To or List-Id; a Sender alone makes no row. Risk: high (outside input)

### GM-14. Categorize senders

As an everyday user, I want services grouped, so that I can work through them by kind instead of as one long list.

Acceptance:

- Each service is placed in one of: Finance, Shopping, Social, Work, Subscriptions, Newsletters, Government, Health, or Unsorted.
- A catalog hit on a domain or a service address names the service, attaches its guide (GM-16), and sets its category.
- If the catalog has no hit, a rule may suggest a category from the kinds the scan already recorded, and the first that applies wins. Statement or invoice maps to Finance, then subscription to Subscriptions, then receipt, order, or shipping to Shopping, then list headers to Newsletters.
- Sign-up, welcome, verify, password or security, mail I sent, and repetition do not assign a category on their own. None of the kinds above leaves the service Unsorted.
- Social, Work, and Health come from the catalog, from me, or from the assistant's suggestion (GM-42), not from a kind rule. Government also comes from a government domain ending, such as `.gov`, `.gov.au`, or `.gov.uk`. Domains are not a second list outside the catalog.
- I can move a service to another category. My move sticks across pause, resume, and a plugin update (APP-05). A newer catalog does not put it back.
- The checklist explains that a group is a place I can move a service out of. The explanation is on screen with AI off, and it is not the assistant.
- I can hide the explanation and bring it back. Hidden stays hidden after a restart, until I bring it back.
- The step finishes with AI off.
- Each row says where its category came from: our list, my mail, the assistant, or me.
- A category the assistant suggested stays marked as a suggestion until I confirm it or move the service. Either makes it mine.

### GM-15. See a suggested order

As an everyday user, I want a suggested order, so that banks and government come before newsletters.

Acceptance:

- The suggestion orders services by importance, and says that it is a suggestion. Categories go by weight: Finance, Government, and Health ahead of Newsletters and Shopping. Within a category, the service with the highest importance score comes first. A service I added by name (GM-32) has no mail and comes last in its category.
- I can reorder, or ignore the suggestion and sort my own way.
- The same explanation as GM-14 says that the order is a suggestion I can change.
- The step finishes with AI off.
- Categories go Finance, Government, Health, Subscriptions, Social, Work, Shopping, Newsletters, Unsorted. On an equal score, more mail comes first, and mail I sent counts; then my order, then name.
- The score adds 3 for an account kind (sign-up, welcome, verify, or security), 3 for statement or invoice, else 2 for a receipt, order, shipping, or subscription. It adds 2 when I wrote to them, and 2 more when I wrote to a team address such as `support@` or `claims@`.
- The score adds 2 when the last mail is within a year, else 1 within three years, and 1 when the first and last mail are two years or more apart. It takes 3 when there is no mail in over five years, and 3 when list headers are the only kind.
- Each row shows the reasons for its score in a few words, such as "bills · you wrote · active". They show with AI off.
- The assistant's answer that I likely hold an account there (GM-42) counts as an account kind.

### GM-43. See one organization as one row

As an everyday user, I want one company's mail from two web addresses on one row, so that I do not update the same account twice.

Acceptance:

- Two rows are one when both their names and their domain labels match, and only the ending differs, such as `example.com` and `example.co.in`. Counts add, the first and last mail span both, and the kinds join.
- Rows that share only a name, or only a domain label, stay apart.
- The merged row keeps the status, category, and guides of the part with more mail. Nothing I recorded on the other part is deleted. Risk: high (loss)
- I can split a merged row back into its parts, and each part gets back what I recorded on it. A split sticks across a new scan and a plugin update. Risk: high (loss)
- The step finishes with AI off.
- A status, category, or guide I set on the merged row goes to both parts when I split it, in place of what each part had before. Risk: high (loss)

## Guided account updates

### GM-16. Open instructions for one service

As an everyday user, I want the guide for the service I am updating, so that I know where to change my email.

Acceptance:

- The checklist list shows the service name, the category, and the status (GM-17). It does not list domains or addresses.
- The open service shows the guide as four task tabs (APP-24): Change email, Other emails, Unsubscribe, and Delete account. Other emails is the addresses kept apart from the sign-in, such as for security codes, alerts, or billing.
- Each tab is a guide of its own. It shows sections, each with a heading and text. The guide may put one or more link buttons on a section, or none. Each button's label and address come from the guide. I can collapse a section. That collapse is forgotten when I leave the service.
- The suggested task's tab opens first and says it is suggested (GM-34). With no suggestion, Change email opens first, and no tab says it is suggested.
- A section I collapse stays collapsed when I switch tabs, until I leave the service.
- Our guide covers only the tasks that fit the service's category. Change email has full steps for every category but Newsletters. Other emails is one line with its link, for Finance, Government, Health, Work, Social, and Subscriptions. Delete account is never covered.
- When our guide does not cover a task, that tab says our sources do not cover it, with the service's help link where the guide has one.
- The Unsubscribe tab offers the unsubscribe link from the newest mail I have from that service that has one, and says that mail's date. A web page link comes first. An email address is offered only when the mail has no web page link, and opens a draft in my mail app for me to send. No other kind of link is offered. The link stays above any guide I wrote for that tab (GM-31). Risk: high (outside input)
- The unsubscribe link comes from my own archive, stays on this computer, and is never in an export (GM-27) or a hand-over (GM-33). Risk: high (privacy)
- The open service also shows how many messages, the earliest and latest date, and the kinds, on one line with the domains and service addresses actually seen in this archive. It does not list every address in the catalog, and it does not show subjects or message bodies. Risk: high (privacy)
- Each tab of a shipped guide lists the pages it came from and the date they were checked (APP-24). Every tab with steps has at least one.
- A guide the assistant found (GM-38) is shown on its tab, marked not checked yet, with a switch back to our guide.
- When we have no guide for the service, every tab says so. I can still mark a status (GM-17). It does not block the rest of the list. I can write my own for any tab (GM-31).
- Opening a link leaves the checklist where it was when I come back.
- A newer guide arrives when the plugin updates (APP-05). My status stays. On a tab where I wrote my own guide, mine stays, and a note says our guide was updated (GM-31).
- The step finishes with AI off.
- An unsubscribe link is offered only as https, then mailto. One off the service's site is marked as GM-29 marks a link, and the mail's date shows in my zone.
- A service set to not to do still opens on its suggested tab, marked suggested.
- Links from every List-Unsubscribe header are combined; the first https on the service's site wins, then mailto.
- A mail with no or a bad Date cannot be the unsubscribe mail.
- A Shopping or Newsletters service whose mail has an unsubscribe link is not missing a guide: its row shows no no-guide mark, and it is not counted as one.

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
- I can search the list by a service's name or one of its domains. The search narrows within the category and status filters, and when it finds nothing there but would in other statuses or categories, the note offers to search them all.
- A category with no services is not shown as a group.
- I can collapse a category group and open it again. A collapsed group still shows its name and how many of its services the filter shows.
- Next opens the next service in the list as it is filtered, and goes back to the first after the last. If that service is in a collapsed group, the group opens.
- The step finishes with AI off.

### GM-31. Write my own guide for a service

As an everyday user, I want to set my own guide for a service, so that it matches what I found and I can find that page again.

Acceptance:

- On any service, I can edit the guide on the tab on screen as sections (APP-24), including whether a section's text is a paragraph or steps and the link buttons on a section, or paste one note. There is no length limit.
- Each tab's guide is separate. Writing mine for Unsubscribe leaves the other tabs as they were. Save, Clear, Cancel, and "Use our guide" act on the tab on screen only.
- I can add a task of my own to a service, as a new tab after ours, with a name I give it and its own sections or note. Blank characters at either end are dropped. An empty name, one that is only blank characters, or one a tab of that service already has, ignoring case, adds nothing. I can rename it, by the same rules, and remove it, which asks first. Our four tabs cannot be renamed or removed.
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
- "Our guide was updated" shows only when the shipped guide is newer and its sections differ from the guide mine was saved against.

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
- A contact with no email is listed and cannot be picked; a twin card is listed once; my own card is left out; the list says why it differs from the archive's count. Risk: high (outside input)
- On the IMAP door, the step says contacts come with a Takeout archive.
- Twin cards match on their first address, ignoring case; the first card's name shows. Of two preferred emails, the lowest rank wins, then the first. Risk: high (outside input)

### GM-20. Edit the message and send

As an everyday user, I want a message I can edit, sent from the new address, so that people learn the new address in my words.

Acceptance:

- A template is filled with my old address and my new address. I can edit the subject and the body before anything is sent.
- Nothing is sent until I confirm, and the confirmation shows the recipient count. Risk: high (irreversible)
- A contact with more than one email is told at one: the one the contact card marks preferred, otherwise the first. Risk: high (irreversible)
- A send failure tells me which recipients failed and lets me retry those. Successful sends stay sent. Risk: high (irreversible)
- Where the plugin cannot send from my new provider, it gives me the addresses and the message to copy into a new message there, and records who I said I told.
- The step finishes with AI off. The template does not require AI to exist or to be edited.
- Each person gets their own message, sent with the sign-in set on Move; a malformed address fails at send. Risk: high (privacy)
- A blank subject or body is refused, with the reason.
- A subject or body of only blanks is refused, with the reason.
- After a send with failures, the text can be edited, and Retry sends the edited text.
- Plain SMTP is used only to this computer; otherwise TLS, and an untrusted certificate fails. Risk: high (privacy)

## Monitor stragglers

### GM-21. Add services the snapshot missed

As an everyday user, I want mail that arrives after the Takeout export to suggest new checklist rows, so that a service I missed is not invisible.

Acceptance:

- This phase watches the new mailbox. The archive cannot show mail that arrives later. Forwarded mail can propose a service that is not already on the checklist.
- Where the new mailbox cannot be read, the step says a newer Takeout archive can be brought in to look for new senders.
- A proposal is not added until I accept it. I can dismiss it.
- Accepting it uses the same statuses as GM-17.
- I can leave this phase and come back. Dismissed proposals stay dismissed.
- A newer Takeout brought in here is read only to look for new senders. It does not replace the archive from Prepare, and it does not clear the move. Risk: high (outside input)
- Watching goes on after the journey is finished, until I stop it on this step.
- The step's help says what is watched, and that nothing is added until I accept it.
- The step finishes with AI off.
- A new sender is proposed only from forwarded mail, by the scan's row rules; a name I added is matched and skipped; Google's own mail is never proposed. Risk: high (outside input)
- Watching reads at launch, every 15 minutes while the app is open, and on Check now, and goes on after the journey finishes.
- An added name matches a sender only by its whole name, ignoring case; mail with forged forwarding headers is proposed like forwarded mail; Google's own mail means google.com and its subdomains. Risk: high (outside input)
- A newer Takeout older than Prepare's is still read; only mail newer than the last scan counts.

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
- Delete warns that the Google account may still hold Drive, Photos, purchases, and Android sign-in, and that this plugin does not remove those. Risk: high (irreversible)
- Nothing is deleted until I confirm with the consequence on screen. I can stop and stay dormant. Risk: high (irreversible)
- Before I choose, the step says how many services are still to do in Accounts, with a link there.
- The journey can be marked finished from either choice.
- Continuing to Google's delete page marks the journey finished, and says the deletion was started on Google.
- The step's help says what each choice keeps, and that nothing is deleted until I confirm.
- The step finishes with AI off.
- Delete is recorded, and the journey finished, before Google's page opens; a finished journey cannot be reopened. Risk: high (irreversible)
- Delete also warns when forwarding is on or Move is not checked, and says removing Gmail needs a non-Gmail sign-in that Google verifies, which can be the new address. Risk: high (irreversible)
- An acknowledged Move count difference counts as checked.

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
- Before it connects, the step names the server it will connect to (`imap.gmail.com`) and says the connection is read-only. Nothing in Gmail is changed, moved, or deleted. Risk: high (irreversible)
- A refused password says so, with an example of the app-password shape, and does not use the danger color.
- Once connected, the step shows the folders and their message counts, read live. The size of the job (GM-02), the scan (GM-13), and the mail copy to the new provider (GM-07) read from this connection in place of an archive.
- Contacts and calendars are not in IMAP. The Move steps for them say they need a Takeout archive, and they can be skipped.
- The app password is not shown again after it is saved, and it is not written into a checklist export (GM-27) or a backup in plain text (APP-21). Risk: high (privacy)
- I can disconnect. Disconnecting forgets the app password and keeps what was already scanned or copied. Risk: high (privacy)
- The step finishes with AI off.
- Spaces and edge blanks in a typed app password are removed, since Google shows it in groups.
- An app password loses all white space, any kind; if nothing is left it is refused before connecting.

### GM-27. Export the checklist

As a power user, I want to export the checklist, so that I can keep a copy outside the app.

Acceptance:

- Export is at the end of the checklist's tabs, for everyone, with no Advanced tag. It always writes the whole checklist, whatever the list is filtered to.
- In the save dialog I choose a Markdown file, which reads well as text, or a CSV file, for a spreadsheet.
- Export writes a file I choose, containing service, category, status, the suggested task (GM-34), and for each task whether a shipped guide existed, or that our sources do not cover it. Where I wrote my own guide for a task, or added a task (GM-31), it contains my sections or my pasted note and its sources for that task, and says they are mine. It does not say whether our guide was updated. It does not contain the address list. A service I added by name (GM-32) is included and says I added it. It does not contain message bodies or the app password. Risk: high (privacy)
- Export works with AI off, including if I never turned AI on.
- The step finishes with AI off.
- The CSV has one row per service, with each tab's guide as plain text in one more cell.

### GM-33. Send my services to Downlink

As an everyday user, I want to send the services on my checklist to Downlink, so that I can ask them what they hold about me without typing them again.

Acceptance:

- Send to Downlink sits beside Export (GM-27). It is shown only when Downlink is installed and on.
- It goes through the app's hand-over (APP-37). I see each service with its name and domains, and I can leave any out. Services marked skipped are left out unless I tick them. Risk: high (privacy)
- Nothing else is sent: no mail, status, category, guide, or address. Risk: high (privacy)
- Sending does not change my checklist. I can send again later, and Downlink adds only the new services (DR-05).
- The step finishes with AI off.
- Send is offered only once a service is ticked. A service with no domains is offered by name.

## Optional AI assistant

These stories do nothing unless AI is on. The journey from GM-01 through GM-27, and GM-31 and GM-32, does not need them. GM-35 to GM-41 are the Guides tab, which finds and checks guides for many services in one run with Claude (added 2026-11-13). GM-42 suggests categories with Claude for the services my mail could not place. It replaces the maintainer's catalog tool, so the shipped catalog is made there too (GM-41).

### GM-28. Ask why a sender was flagged

As an everyday user, I want to ask why a sender is on the list, so that I can decide whether the category is right.

Acceptance:

- With AI off, the row already shows the category and the kinds of mail that matched (GM-13), which is enough to recategorize (GM-14).
- With AI on, I can ask about the current row. The answer sits next to the step's explanation and does not replace it. The answer does not change the category unless I move it myself.
- Turning AI off leaves the row and my status intact.
- The underlying step finishes with AI off.
- The assistant is shown the row's name, category, and the kinds that matched, never counts, years, or addresses.

### GM-29. Ask how to change the email on a service

As an everyday user, I want a guide I can ask for when ours is missing or stale, so that I can save the steps and edit them.

Acceptance:

- With AI off, GM-16 is the guide: the shipped sections, or an honest gap when we have none. My own guide (GM-31) is shown where I wrote one.
- With AI on, I can ask in the side panel. If no guide is on screen, I can ask it to find one. If a guide is on screen, I can ask it to check for newer steps. The reply is a structured proposal in the panel. It does not replace the guide on screen.
- Finding or checking steps can use two tools, Search the web and Read a web page, on a server I connected (APP-32), as I allowed for this plugin (APP-33). The search sends the service name and words of ours. Up to 3 https addresses from its results are then read. With neither allowed, or none connected, the panel says so, and the answer can only come from what the model already knows, marked as possibly out of date. With only Search the web allowed, the answer rests on the results, and the panel says no page was read. With only Read a web page allowed, the panel says it needs the search.
- Only the Find and Check buttons call a tool or make a proposal. A question I type about a proposal is ordinary chat.
- Find and Check are for the task on the tab on screen, including a task I added. The search then also sends that task's name. The proposal names that task, and Save stores it as my guide for that tab only.
- A link in a proposal shows its whole address, and it does not open from the panel. The app marks an address whose site is not one from my mail, when the service has any. Another address on the same site is not marked. Risk: high (outside input)
- Save leaves out a link that is not https, and the panel says so before I save. Risk: high (outside input)
- A reply whose steps are broken, such as punctuation alone or stray code, offers no Save, and the panel says it could not use the answer. Risk: high (outside input)
- A proposal lists its sources, each with its whole address, and they do not open from the panel. The app marks one as it marks a link. A source shows only if it is https and its page was read through a connected tool. With no tool, a proposal has no sources. Risk: high (evidence)
- The prompt is the service name, its domains, and the name of the task on the tab on screen. It does not include mail, subjects, bodies, or addresses. Risk: high (privacy)
- With Claude as the model (APP-44), Find and Check use Claude's own web search and page reading in place of a connected tool. The panel says Claude chose the searches and pages, and lists the pages it read as sources. The checks on links and sources above still apply.
- Save stores the proposal and its sources as my guide (GM-31). If I already wrote one, Save asks, then replaces it. The shipped guide is unchanged. "Use our guide" still returns to the shipped sections.
- The proposal does not mark the row done.
- Turning AI off leaves the shipped guide, my own guide, and the status intact.
- The underlying step finishes with AI off.
- With Claude as the model, Find and Check follow GM-37's rules: pages only from the service's own domains, and a guide that fails its checks is dropped. Risk: high (outside input)
- With Claude, a guide with a non-https link is dropped; with another model only that link is left out.
- The limit of 3 pages read is for my own tools; with Claude, the run's cap limits what it reads.
- With Ask each time, each tool call asks when its text is known: the search, then each page to read. Declining goes on as for that tool not allowed. Risk: high (outside input)
- A reply over 256 KB (262,144 bytes) is refused with a message and saves nothing, for every model, Claude too. Risk: high (outside input)
- More than 3 search results: the first 3 in result order are read. Reads come only from the search's addresses.
- An empty search, or one that fails, ends with its message; a failed page read is skipped and counts toward the 3.
- A cut-off or unreadable reply says it could not be read, and offers a retry.

### GM-30. Draft the notification

As an everyday user, I want a first draft of the "I have moved" note, so that I can start from something other than a blank template.

Acceptance:

- With AI off, GM-20 still provides an editable template with both addresses filled in.
- With AI on, a draft replaces the template body only after I ask for it. I can discard the draft and return to the template.
- Nothing is sent until the same confirmation as GM-20.
- Turning AI off keeps whichever body I last edited.
- The underlying step finishes with AI off.
- The draft request holds both addresses and the current body, never contact names.

### GM-42. Suggest categories with the assistant

As an everyday user with the assistant on, I want a category suggested for the services our list and I have not placed, so that my insurer is not lost among 300 Unsorted rows or filed under Shopping.

Acceptance:

- With AI off, the checklist places services by our list, my mail, and my moves (GM-14), and the order works (GM-15). Turning AI off returns me to that path and keeps every suggestion and its mark.
- With AI on and Claude connected, the checklist offers Suggest categories for the services not placed by our list or by me.
- Nothing is sent until I press it. A confirmation lists what is sent for each service: its name and its domains, never mail, subjects, counts, years, or addresses. It shows the estimated cost, billed to my Claude account. Risk: high (privacy)
- For each service the answer is one of the categories, and whether I likely hold an account there: yes, no, or unsure.
- An answer that is not one of those, or not in Claude's shape, leaves that service as it was. Risk: high (outside input)
- A suggested category is marked as the assistant's (GM-14). A category I moved or confirmed is never changed by a suggestion.
- A service that fails is not retried on its own, so nothing costs money I did not start. Risk: high (money)
- The underlying step finishes with AI off.
- An answer with a valid category but a missing or odd account answer applies the category, and the account counts as unsure.
- The name sent is the row's name from the scan: its domain label or its mailing list's name, never a sender's display name. Risk: high (privacy)
- After a run, the checklist says how many categories were suggested, with Show them, which lists only those services, and Confirm all.
- Confirm all makes every suggestion still marked mine at once. Each can still be confirmed or moved on its own.
- An answer for a service that was not sent changes nothing on my checklist and adds no service.
- If the app closes, AI is turned off, or Claude is disconnected during a run, the suggestions already made stay, marked as the assistant's, and nothing more is sent.

## Find guides in bulk

The Guides tab, added 2026-11-13 (D-GM-065). It finds guides for many services in one run, the most important first, with Claude and its web tools (APP-44). It covers a first import with no guides fetched yet, our guides and fetched guides that may be out of date, and services with no guide at all. Everything here needs AI on and Claude connected. With AI off, the checklist, our guides, and my own guides work as before.

### GM-35. Open the Guides tab

As an everyday user with the assistant on, I want one place that shows which services still need a guide, so that I fetch them in one go instead of one at a time.

Acceptance:

- With AI on, Accounts has a Guides tab between Checklist and Tell your contacts. Its status says how many key services have no guide, such as "5 to find". Key services are those in Finance, Government, Health, Work, Social, and Subscriptions. With AI off, the tab is not shown, and nothing else on Accounts changes.
- The tab has three views: Find new, Check existing, and Review. Each view's name shows its count.
- Find new lists the checklist's key services with no guide on a task their category asks for (GM-36), then the other such services, folded under Other services. Check existing lists services whose guide may be out of date (GM-39). Review lists guides found by the assistant that I have not checked yet (GM-40).
- After a first scan, before anything is fetched, Find new opens first and says that services with our guide already have one. When Find new is empty, the tab opens on Review if it holds anything, else Check existing.
- When a key service has no guide, the checklist's progress bar has a line that leads with what is covered, such as "Guides for 9 of your 14 key services. Find guides", which opens the tab. I can hide that line, and hidden stays hidden after a restart.
- A new scan or a service I add (GM-32) appears in Find new. A service I remove leaves the tab.
- The tab explains itself in a help strip (APP-23): what is sent, that Claude chooses the pages it reads, that it costs money on my Claude account, and that every guide it finds is marked not checked until I check it. I can hide it.
- If Claude is not connected, the tab says so, with a button to Settings (APP-44), and lists the services without selection boxes.
- The "to find" count and the progress bar count the key services Find new lists: no guide, or a guide missing a task its category asks for. The services under Other services are not counted.

### GM-36. Pick what to fetch, most important first

As an everyday user, I want the most important services picked for me, so that my bank gets a guide before a shop I used once.

Acceptance:

- The list is in the checklist's order (GM-15), with my own reordering. Each row shows the service name, its category, why it is listed (no guide, or which tasks are missing), and its estimated cost.
- The rows are grouped by category, as the checklist is. I can tick or untick a row, a whole category, or all. Services I marked done, skipped, or delete account instead are left unticked, and their row says why.
- When I open Find new for the first time, the key services with the highest score (GM-15) are ticked, until their estimate reaches the run's cap (GM-37). The services under Other services start unticked. Once I change a tick, my ticks stay until a run uses them. Risk: high (money)
- Which tasks are asked follows the category: Change email in full for every category but Newsletters, and a one-line Other emails for Finance, Government, Health, Work, Social, and Subscriptions. A Newsletter needs no fetch, since its unsubscribe link comes from my mail (GM-16), so it is not listed. I can add Delete account for one service on its row. A task I added myself (GM-31) can be ticked too.
- A service whose tasks already have my own guide (GM-31) is not listed for those tasks.
- Under the list: how many services are ticked, the estimated total, and the cap, such as "12 services · about $0.95 · cap $5.00". The estimate says it is an estimate. Risk: high (money)
- I can search the list by name, and filter it by category.
- Nothing is sent until I press Fetch (GM-37). Risk: high (money)
- A Newsletters service is listed for a task I added myself, for that task only.
- Ticking goes down the score while the total is at most the cap, and stops at the first service that would pass it; it does not skip to cheaper ones. Risk: high (money)
- A service whose only kind is mail I wrote is passed over by the first ticks, as a held row is, and ticking goes on past it. A team address I wrote to, or the assistant's answer that I likely hold an account there (GM-42), makes it count. It stays listed in its place. Risk: high (money)
- Above the list I pick the tasks this run asks, for every ticked service: Change email, Other emails, and Delete account. Change email and Other emails start as each category says, and Delete account starts off. The estimate follows what I pick. Risk: high (money)

### GM-37. Fetch guides with a cost cap

As an everyday user, I want to see what is sent and what it may cost before I start, and to stop at a limit, so that a run never costs more than I chose.

Acceptance:

- Fetch opens a confirmation that lists what is sent for each service: its name, its domains, and the task names. It never holds mail, subjects, bodies, message counts, or addresses. It says Claude will search the web and read pages it chooses, and that the cost is billed to my Claude account. Risk: high (privacy)
- The confirmation shows the estimated total and the cap for this run, $5.00 the first time. I can change the cap there. The next run starts with the cap I last used. Risk: high (money)
- While the run goes, each service shows its state: waiting, searching, done, left out with the reason, or failed with the reason. The spend so far shows beside the cap. The run continues if I leave the tab or the plugin, and the app's status bar shows it.
- Stop finishes what is in progress, keeps every guide already found, and starts nothing more.
- The run never starts a service whose estimate would take the spend past the cap. Spend can pass the cap only by what a service already started costs, and the confirmation says so. Risk: high (money)
- When the run ends, a summary says how many guides were found, how many services were left out and why (such as "help page refused the request"), and what it spent. Each guide goes to Review and to its service (GM-38).
- A service that was left out or failed stays in Find new with its reason, unticked. Nothing is retried on its own, so nothing costs money I did not start. Risk: high (money)
- If Claude refuses my account, such as for a wrong key or no credit left, the run stops, and I see what Claude said, without my key. Risk: high (privacy)
- If one service's request times out, or Claude is overloaded or limits the rate, that service fails with the reason and stays in Find new, and the run goes on.
- Claude may read only pages on the service's own domains. A service whose help pages are elsewhere, or that has no domains, is left out with the reason. Risk: high (outside input)
- A guide whose links or sources fail the checks (https, on the service's domains, a page Claude read) is not kept, and its service says why. Risk: high (outside input)
- Closing the app during a run ends it at once: the service in progress fails as stopped, its spend so far counts, and quitting does not wait. The next start says the run was stopped and keeps what it found.
- When the next service's estimate would pass the cap, the run ends there, and the rest stay ticked in Find new.
- Turning AI off or disconnecting Claude during a run ends it as closing the app does.
- A reply that is cut off or not in Claude's shape fails that service with the reason, and the run goes on.
- A run is either Find new or Check existing, never both.
- A service's own domains include their subdomains, never catalog domains my mail never used. Risk: high (outside input)
- A found guide over 262,144 bytes is refused when it is read back. Risk: high (outside input)
- If Claude refuses my account during a run, every guide already found is kept, as when I press Stop. Risk: high (loss)
- When the pages Claude read do not say how to change my email, the service's Change email is kept as not in its sources, and the service does not fail.

### GM-38. See and check a fetched guide

As an everyday user, I want a guide the assistant found to show on its service right away, clearly marked, so that I can use it now and check it when I get to it.

Acceptance:

- A fetched guide shows on its task tab (GM-16) with a mark: "Found by the assistant on <date>. Not checked yet." Its sources and their checked date are under the last section, as for our guide. Risk: high (outside input)
- On that mark: Mark checked, Edit, and Discard. Mark checked keeps the guide and changes the mark to "Found by the assistant, checked by you on <date>". Edit opens the guide editor (GM-31). Save makes it my own guide, with its sources kept as the sources for the first version, and the found copy goes, so my edits are never sent in a later check. Discard asks first, then removes it.
- When we also ship a guide for that tab, a switch shows Ours and Found. It opens on Found while the found guide is newer than ours. Switching changes only what is shown. Each keeps its own sources.
- My own guide (GM-31) comes first. When I wrote one for a tab, a found guide for that tab is shown only through the switch, as Mine, Ours, and Found.
- A found guide stays on this machine. It is in an export (GM-27) only as my guides are, with its mark. Risk: high (privacy)
- A plugin update that brings our guide for a tab with a found guide keeps the found guide, and shows Our guide was updated (GM-31).
- Turning AI off keeps every found guide, its mark, and the switch. Only fetching needs AI.
- A fetched guide never sets a status (GM-17), and its suggested task follows the same rules as ours (GM-34).
- Found opens first while the found guide's checked date is later than ours; on the same day, Ours opens.
- With AI off, a found guide keeps Mark checked, Edit, Discard, and flag as wrong.
- Newer and same day compare calendar days in my zone.
- Discard removes only the found guide; our guide and my own guide for that tab stay. Risk: high (irreversible)
- Saving an edited found guide on a tab where I already wrote my own guide asks first, then replaces mine.

### GM-39. Check existing guides for newer steps

As an everyday user, I want to see which guides may be out of date and check many at once, so that I do not follow steps that changed.

Acceptance:

- Check existing lists services whose guide on a task may be stale: our guide or a found guide checked more than 12 months ago, or one I flagged. Each row says which guide and why, such as "Ours, checked Nov 2025". My own guides are not listed.
- On any guide, I can flag it as wrong, with an optional reason that stays on this machine. A flagged guide is listed here, and the reason is not sent. Risk: high (privacy)
- Picking, the cost estimate, the cap, the confirmation, and the run work as in GM-36 and GM-37. A check costs less than a new guide, and the estimate says so. Risk: high (money)
- The request holds the current sections and why they may be stale. Claude may answer that they still match. Then the guide stays as it was, its checked date and sources change, and no "updated" note appears.
- When the steps changed, the new guide is a found guide (GM-38), not checked yet, and our guide stays behind the switch. It replaces an older found guide for that task. Ours and mine are never replaced. Risk: high (outside input)
- Either answer clears the flag on that guide.
- The step finishes with AI off: without it, each stale guide still shows its date on its service in the checklist.
- A found guide is stale by its own checked date. One I have not checked yet stays in Review, not Check existing.
- When a check keeps our guide and a later plugin update brings it again, the newer checked date wins; "Our guide was updated" shows only when the shipped one is newer.
- I can flag our guides and found guides, never my own.
- Checked on the same calendar day 12 months back, in my zone, is not stale yet.
- A flagged found guide I have not checked yet stays in Review.
- If a check fails, is stopped, or its answer is not kept, the guide stays as it was, with its date, its sources, and my flag. Risk: high (loss)
- I can remove my flag from a guide. It then leaves Check existing unless it is stale.

### GM-40. Review found guides in bulk

As an everyday user, I want to clear many found guides at once, so that checking 30 guides is not 30 trips through the checklist.

Acceptance:

- Review lists each service with a found guide not checked yet, once, newest run first, grouped by run with its date and spend. Each row shows the service, the tasks found, and any warning, such as a task the sources did not cover.
- Clicking a row opens it: a tab for each task found, each showing the guide beside our guide for that tab, if we have one, with its sources. The checklist is not opened.
- I can tick rows, or all in a run, then Mark checked or Discard; a tick takes every found guide of that service. Discard asks first, and says how many go. Risk: high (irreversible)
- Edit opens the ticked guides one after another in the guide editor (GM-31). Save and next saves one as my own guide (GM-38) and opens the next. Skip opens the next and leaves that one as it was. Back opens the one before. Stop editing goes back to Review.
- Review is a view, not a gate. A guide in Review already shows on its service (GM-38).
- An empty Review says there is nothing to check.
- After I discard a found guide, its service is back in Find new.
- Back or Stop editing with edits not saved asks first: save them, discard them, or stay.

### GM-41. Add a checked guide to the shipped catalog

As the maintainer, I want to send a guide I checked into the plugin's catalog from the same screens, so that there is one tool to keep up, not an app and a separate catalog tool.

Acceptance:

- Only a developer build shows this. An everyday build has no trace of it.
- On a checked found guide, on its service's tab, Add to shipped catalog writes that service's file in the plugin's catalog folder in my copy of the repository, with the service name, its public domains, its category, the guide's tasks, their sources, and the date checked.
- It never writes message counts, kinds, dates of mail, addresses, the unsubscribe link from my mail, my flags, or anything else from my archive. Risk: high (privacy)
- It leaves Delete account out of the file, since our guides never cover it (GM-16). The preview says that guide stays on this computer.
- Before writing, it shows the file as it will be, beside the file it replaces, if any. Nothing is committed. I commit it on a branch and land it by pull request, as any change. Risk: high (irreversible)
- A guide that still matches our guide changes only its checked date and sources, so users do not see "Our guide was updated" for nothing.
- Building and testing it use only the synthetic archives from `tools/testdata`. A real Takeout is opened only by me, on my own machine. Risk: high (privacy)
- A service I moved to another category is written under the catalog's category.
- A found guide for a task I added myself is left out, with the same preview note as Delete account.
- A guide still matches ours when its sections and links are the same after trimming spaces; case counts.
- For a service the catalog lacks, it writes my category and only the domains of the guide's own links and sources, never one seen only in my mail. Risk: high (privacy)
- An everyday build has none of it compiled in: no control, text, or code.
- Closing the preview without writing leaves my copy as it was, and writing changes only that service's file. Risk: high (irreversible)
- In a developer build, the Guides tab has a Shipping list: each service with a checked found guide whose file would differ from my copy, with what would change. I tick services and add them at once.
- Adding several shows one preview: each file as new, changed, or date only. I open one file at a time to see it beside the file it replaces, then write them all. Risk: high (irreversible)
- A service whose guides still match ours is left out, and the list says how many. One tick puts them back in.
- Every file is checked before any is written. The ones that pass are written, and each one that fails is named with why, so none is left half written. Risk: high (irreversible)
- Adding several writes the same file for each service as adding it on its own, and writes only the ticked services' files. Risk: high (privacy)
- Add to shipped catalog also shows on my own guide for one of our tasks when I saved it from a side-panel proposal (GM-29) and it still has a source. A guide I wrote by hand, or one whose sources I all removed, does not show it.
- For such a guide, Save was the check: the date I saved it is the checked date in the file, with no Mark checked.
- If I edited it after Save, the preview says it was edited since it was found, and the file keeps the sources for the first version (GM-31). Risk: high (evidence)
- The Shipping list includes these guides, and each row says whether its guide came from a Guides run or the side panel.
- If my copy's file for a service changed after the preview showed it, that file is not written, and it is named with why. Risk: high (irreversible)
