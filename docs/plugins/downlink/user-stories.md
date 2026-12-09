# Downlink user stories

Stories for the plugin journey in [overview.md](overview.md). App shell behavior (install, pause, resume, settings, step help) is in [the app stories](../../app/user-stories.md).

Every story in the phases finishes with the AI assistant off and with no model downloaded. The last section is the optional assistant. Those stories name the path that already exists without them.

The overview and every step explain themselves in step help (APP-23), which the user can hide one step at a time. Each step story says what its help covers.

The letters, the deadline rules, and the regulators are shipped data, one row per law. They are read against the law text before they ship. See Q-079 in [open-questions.md](../../log/open-questions.md#not-tied-to-a-chunk-yet).

## Overview

### DR-01. See where my requests stand

As an everyday user, I want one page that shows every request and what each is waiting on, so that I can come back after weeks and know what to do next.

Acceptance:

- The overview shows the four blocks (Prepare, Ask, Wait, Follow up) and how many requests are in each.
- It lists what is due in the next seven days, and what is late, each with the company, what was asked, and the due date.
- It counts requests by status (DR-10). A request past its due date that is not closed or answered in full counts as late.
- It suggests one next step: a late request first, then the earliest due, then a request not sent yet, then picking a company. The rest stays visible and I can open any request.
- Before I have picked a company, it says what the plugin does and opens on Where you live.
- What it shows is worked out from today's date each time I open it, so a request that went late while the app was closed shows as late.
- The overview's help says what each block holds, that the plugin never sends anything for me, and that the data stays on this machine.
- The step finishes with AI off.
- When where I live is set and I have no companies, the overview opens on Pick companies.
- A due erasure check (DR-15) is a next step after late requests, until I make the new request or drop it.
- Prepare shows Not started, In progress, or Done. Ask counts companies and unsent requests. Follow up holds late, refused, and answered requests; Wait holds the other sent ones.
- Due in the next seven days is today to today plus seven, both counted. The most late request has the most days past its due date; ties go by company name.
- A refused request, or one waiting on my ID, is never late. In Late and due soon, an erasure check lists after late and due-soon rows.
- Prepare shows Done once where I live is set and a company is on my list. Ask counts companies with no request and requests not sent.

## Prepare

### DR-02. Say where I live

As an everyday user, I want to say where I live, so that the plugin uses the right law, deadlines, and regulator.

Acceptance:

- I pick a country from a list. The EU and EEA countries and the UK are covered. They each name the law (GDPR or UK GDPR) and the regulator I complain to. Risk: high (evidence)
- For Germany, I also pick my state, because each state has its own regulator.
- If I pick a country that is not covered, the plugin says plainly that this version covers only the EU, the EEA, and the UK. It does not pretend another law is the same. I can still keep a record of a request by hand, with no due date worked out. Risk: high (evidence)
- I can change where I live later. A request already sent keeps the law and the due date it was sent under, and says so. Risk: high (evidence)
- The step's help says the law that protects me depends on where I live, and that whether it reaches a company outside Europe is for the company to answer, not the plugin.
- The step finishes with AI off.
- A request not sent yet takes the new law when its letter is unedited. An edited letter keeps my text, with a note to check it. Risk: high (evidence)
- A complaint goes to the regulator for where I live now. A sent letter keeps the law it was sent under.
- After a move to a country not covered, an unsent, unedited letter becomes a request kept by hand, with no due date.
- After a move to a country not covered, an unsent letter I edited becomes kept by hand too, with my text and a note to check it.

### DR-03. Pick companies from the list

As an everyday user, I want to find a company in a list with its privacy contact, so that I do not have to hunt for the right address.

Acceptance:

- I can search the shipped list by name. Each company shows its privacy email, its web form, or its postal address, whichever it has, and the date the entry was checked.
- Search ignores case and accents, so "bucher" finds "Bücher".
- Companies relevant everywhere or in my country come first, then the rest. Nothing is hidden.
- With the search empty, the step lists the companies on my list.
- I can pick several companies. Each one I pick is added to my list as a request not started.
- Picking a company already on my list opens it, with a line saying it is already there.
- A company's entry can say the law may not reach it, when the list knows. I can still add it.
- A newer list arrives when the plugin updates (APP-05). A request already sent keeps the address it was sent to.
- The step's help says where the list comes from, that it may be out of date, and that the company's own privacy policy has the last word.
- The step finishes with AI off.
- When I pick several companies and some are already on my list, all the new ones are added and the first new one opens.
- Not started and not sent are one status, Not sent, counted in the Ask block.
- A company I picked stays, with its contact, when a new list drops it.
- Search lists entries relevant where I live first, then by name.

### DR-04. Add a company the list does not have

As an everyday user, I want to add a company myself, so that any company I deal with can be asked.

Acceptance:

- I give a name, and at least one of an email, a web address for a form, or a postal address. Blank or space-only values add nothing.
- An email that is not an address, or a form address that is not a web address, says what is wrong under the field, and Save waits. Risk: high (outside input)
- A name that matches a company already on my list, ignoring case and blank characters at either end, opens that company instead.
- The row says I added it. I can edit its contact or remove it. Remove asks first, and says its requests go with it.
- The step's help says where a privacy contact is usually found: the privacy policy, often near "data protection" or "your rights".
- The step finishes with AI off.
- A name I add that matches a list entry not on my list uses the list entry, and says so.
- A form address must be https. Risk: high (outside input)
- Editing a company's contact after a request was sent leaves the sent request's address as it was.
- Blank characters include the no-break space and other Unicode white space, but not zero-width marks.
- A name typed with a decomposed accent matches the same name typed whole, for every letter.
- A name that matches a list entry uses that entry, with the contact I typed.
- Quoted local parts, domain literals, and internationalized emails are accepted. A name stops at 200 characters, with a message. Risk: high (outside input)
- A company I add gets the registered domain of its email or form address.
- The 200-character limit counts code points.
- A company I add whose email and form are on different domains gets both.
- Email and form addresses are trimmed, then accepted; an https form address with a user name, port, or IP host is accepted. Only a company name has a length limit.
- A typed name not on my list is a new company, even on a known domain.

### DR-05. Bring in services from Uplink

As an everyday user who moved my email with Uplink, I want the services I found there in my list, so that I do not type them again.

Acceptance:

- This story applies only when Uplink is installed and has a checklist.
- The hand-over starts in Uplink (GM-33), never in Downlink. Downlink cannot read Uplink's data (APP-37).
- What arrives is only each service's name and its domains. No mail, status, guide, or address is sent. Risk: high (privacy)
- Each service arrives as a company not started. A service that matches a company in the shipped list, by domain or by name, takes that company's contact. One that matches nothing arrives with no contact, and asks me for one (DR-04) before a letter can be made.
- A domain matches when it shares the list entry's registered domain, so `mail.example.com` matches `example.com`. A name match counts only when no domain matches.
- A service already on my list is not added twice.
- Downlink says which services came from Uplink and when. A later hand-over adds only the new ones.
- The step finishes with AI off.
- A service I removed is not added back by a later hand-over. Already on my list means the same registered domain, then the same name.
- Registered domains use the Public Suffix List with its private section, so `a.github.io` does not match `b.github.io`; a domain that is itself a suffix matches only itself.
- A service I removed is not added back: its registered domain stays on a skip list.
- A service takes the first of its domains that matches a list entry. Two services that match one company make one company, with the first service's name.
- A service with no name is skipped. A blank, URL, IP, or address-like domain is dropped, and a trailing dot removed. At most 20 domains are kept. Risk: high (outside input)
- A hand-over lands whole or not at all. A matched service keeps its Uplink name, with the list's contact. Risk: high (outside input)
- A service with no usable domain is added by name only; once removed, its name joins the skip list.
- An Uplink name is cut to 200 code points, and control characters dropped. Repeated domains are dropped before the 20 are counted. Risk: high (outside input)
- A later service is skipped when its domain or its folded name matches a removed company.

## Ask

### DR-06. Choose what to ask

As an everyday user, I want to choose what I ask a company for, in plain words, so that I ask for what I actually want.

Acceptance:

- For one company I choose one or more of: a copy of my data (access), deletion of my data (erasure), an end to marketing (objection), and a correction. They go in one letter.
- Each choice has one line of what it gets me, and one of what it does not. Erasure says the company may keep what another law requires it to keep, and that it may close my account. Correction asks me what is wrong and what it should say.
- Access is suggested first, because it shows what the company holds before I ask for anything else.
- I can make a new request to the same company later, as its own request with its own dates.
- The step's help says what each request means, with the article it rests on.
- The step finishes with AI off.
- I can have one open request of each kind to a company; a new one waits until it closes.

### DR-07. Read and edit the letter

As an everyday user, I want the letter written for me and in my hands, so that I can send it as it is or change it.

Acceptance:

- The letter is the shipped template for my law and what I chose, with the company, today's date, and the deadline filled in.
- It names what the company needs to find me: my name and the address or account I use with them. I fill those in. I can add a customer number or other reference, and the plugin says only to add what the company already has. Risk: high (privacy)
- The details I give are kept for the next letter to the same company, and offered, not filled, for a letter to another one. Risk: high (privacy)
- I can edit the letter freely. A note says the template's wording is what the law asks for, and "Use the template" puts it back.
- A letter with a blank I was asked to fill says which one, and I can still go on.
- The step's help says why each detail is asked for, and that the letter does not need a reason for asking.
- The step finishes with AI off.
- When I change where I live, requests not yet sent switch to the new law and their letters are drafted again. A hand-kept company in an uncovered country gets a plain letter and reminder, and no complaint.
- A bracket blank such as [your name] left in the letter is named before I send it.
- Only the template's own blanks count; they are named when I copy the letter or open the draft or form.
- The address I use with a company is free text. An emptied letter is not saved, and Next is off.
- A template blank left in is also named when I save the letter for post or mark it sent.
- A dropped kind, article, or due date in my own edit warns before I send, with the assistant on or off. Risk: high (evidence)
- A letter sent by post names its due date from the day it should arrive, the day written plus my law's post days (DR-09). If I post it later, the request's due date decides and the letter is not redone; the help says to post it the day it is written. Risk: high (evidence)
- "Use the template" asks before it replaces my own edit.

### DR-08. Send it myself

As an everyday user, I want to send the letter the way the company accepts, so that it reaches them, and the plugin knows when.

Acceptance:

- I can copy the letter, open it as a draft in my mail app addressed to the company's privacy email, or open the company's web form. Only the ways the company has are shown.
- A letter too long for a mail draft opens the draft with the subject only, and says to paste the letter, which is already copied.
- For a letter by post, I can copy or save the letter and send it myself.
- Nothing is sent by the plugin. Opening a draft or a form leaves it to me. Risk: high (irreversible)
- I mark the request sent and give the date. Today is the default. The date and the letter as it was then are kept. Risk: high (irreversible)
- Marking it sent starts the deadline (DR-09). I can correct the date later, and the due date follows.
- The step's help says to keep the company's reply or receipt, and that a reference number they give is worth noting (DR-10).
- The step finishes with AI off.
- The kept letter as sent keeps the dates it was made with when I correct the sent date.
- A sent date after an event already recorded, such as acknowledged, is refused with the reason. Risk: high (evidence)
- A draft is too long when its mail address passes 1,800 characters. Today is this machine's local day.
- Correcting the sent date moves a guessed arrival date, and keeps one I entered.
- Mark sent refuses an empty letter.

## Wait

### DR-09. See when the answer is due

As an everyday user, I want to know when each company has to answer, so that I know when to act.

Acceptance:

- Each sent request shows its due date and the days left, worked out by my law's rule. The rule is shown in words, such as "one month from the day they got it", and says that a last day on a Saturday, Sunday, or public holiday moves to the next working day. Risk: high (evidence)
- The day the company got the request is day one. For email and web forms that is the day I sent it, unless I change it. For post it is the day I enter as the day it arrived, or, if I do not know, a few days after I sent it, marked as a guess. Risk: high (evidence)
- The number of days for that guess comes from my law's shipped data, so the legal reading sets it.
- A company that claims more time (DR-10) moves the due date by at most what the law allows, and the request says it was extended and why. Risk: high (evidence)
- A request past its due date that is not closed or answered in full shows as late, on the request and on the overview. A refused request moves to complaint instead.
- The step's help says what the deadline is, when a company may extend it, and what I can do when it passes. It says Downlink moves a due date off a weekend but not off a public holiday, so a date on a holiday where the company is gives them one more working day.
- The step finishes with AI off.
- An extension past what the law allows moves the due date only to the law's limit; the company's date shows as a note, and the law's date decides late, days left, and the reminder. Risk: high (evidence)
- An arrival date after today or before the sent day is refused. Risk: high (evidence)
- A guessed arrival is worked out again from my law's current data, so an update to that data can move it; a date I entered never moves.

### DR-10. Record what happened

As an everyday user, I want to note each thing the company did, so that I have the whole story when I need it.

Acceptance:

- The statuses are: not sent, sent, acknowledged, waiting on my ID (DR-11), extended, answered in full, answered in part, refused, and closed (DR-14). Late is shown, never chosen.
- Each status change keeps its date, today by default, and an optional note. The history is listed in order on the request. Risk: high (evidence)
- Extended asks for the new due date the company gave. A date past what the law allows is kept, and the request says the law allows less.
- Answered in full or in part shows what a full answer contains for what I asked. For access: a copy of the data, the purposes, who it was shared with, how long it is kept, where it came from, and my rights. I tick what came. Anything not ticked offers a reminder (DR-12). Risk: high (evidence)
- Refused asks for the reason they gave, and offers a complaint (DR-13).
- I can note a reference number the company gave. Later letters to that company include it.
- The plugin does not keep the files or the reply. The help says to keep them myself.
- The step finishes with AI off.
- I can undo the last status change I recorded, and the history shows the undo.
- Answered in full means every item I asked for is ticked. With any unticked, a reminder is offered.
- No date is after today, and no event is before the sent date. Undo takes back one change, and the undo survives a restart. Risk: high (evidence)
- Extended needs a date after today; one earlier than the due date brings it forward, within the law. Refused can be saved with no reason. Notes have no length limit.

### DR-11. When a company asks for proof of who I am

As an everyday user, I want to know what proof is reasonable and how it changes the deadline, so that I do not hand over more than I need to.

Acceptance:

- I mark the request waiting on my ID, with the date they asked. The deadline pauses, and the request says so. Risk: high (evidence)
- The plugin explains what is usually reasonable: replying from the address I use with them, or logging into my account. It says a company should ask only for what it needs to be sure it is me, and that a passport or ID card is rarely needed for an online account.
- When I send the proof, I mark it with the date. The deadline runs again from the day the company gets it (for post, DR-09's guess): under the GDPR the days left resume, and under the UK GDPR a new month starts. Risk: high (evidence)
- If I think the request for proof goes too far, the plugin offers a reply that says so, which I send myself. By email it says I write from my account's address; by post or form, that my details match my account. Marking it sent adds it to the request's history, with its date, and the deadline stays paused.
- The plugin never asks for, stores, or attaches an ID document. Risk: high (privacy)
- The step's help says what an ID check does to the deadline under my law, that a company that asked for proof late may not have stopped the clock at all, and what to do if it seems too much.
- The step finishes with AI off.
- Under the UK GDPR, proof starts a new period from its arrival and drops an extension claimed before. Under the GDPR, the due date and the extension's limit move later by the paused days, arrival day minus ask day, before the weekend move. The status goes back to the one before the ID ask. Risk: high (evidence)
- A request that was extended goes back to extended after proof, with the new due date.
- Undoing the proof puts the request back to waiting on my ID, with the deadline paused, and brings back any extension the proof dropped. Risk: high (evidence)

## Follow up

### DR-12. Send a reminder

As an everyday user, I want a reminder letter when a company is late or leaves things out, so that I can push without writing it myself.

Acceptance:

- A reminder is offered on a late request, and on one answered in part.
- The letter names the first request, the date it was sent, the due date, and, for a part answer, what is missing. I can edit it, and send it myself as in DR-08.
- I mark it sent, with the date. A reminder does not move the legal due date. The request says the deadline has already passed only when it has; a reminder after a part answer before the due date names what is missing and the due date.
- The plugin suggests waiting after a reminder before a complaint for the days my law's data gives, 14 under the GDPR and 30 under the UK GDPR, the last day counting. I can start a complaint from the request at any time; it is only suggested in DR-13's cases.
- The step's help says a reminder is not required by law, and why it often works.
- The step finishes with AI off.
- I can send more reminders by hand; the plugin suggests only one.
- A template blank left in a reminder is named before I send it.
- A reminder date after today or before the sent date is refused.
- Under the UK GDPR the reminder also asks the company to treat it as a complaint under section 164A of the Data Protection Act 2018, and says I will complain to the regulator if I do not hear back. Risk: high (evidence)
- The reminder as it was when I marked it sent is kept with the request, and later edits do not change it. Risk: high (evidence)
- An unsent reminder I edited keeps my edit.

### DR-13. Complain to the regulator

As an everyday user, I want a complaint ready with the dates filled in, so that I can take it further without starting from nothing.

Acceptance:

- A complaint is offered on a late request, a refused one, and one answered in part after a reminder.
- It is addressed to the regulator for where I live (DR-02), with its complaint page or address from the shipped law data. Risk: high (evidence)
- It holds the company, what I asked, each date from the request's history, and what went wrong. I can edit it. Risk: high (evidence)
- It lists what the regulator usually wants attached: my request, any reply, and the reminder. The plugin does not attach anything. It tells me which of those it has a copy of (the letters as sent) and which I keep myself.
- I send it myself, through the regulator's page or by mail, and mark it sent, with the date. I can note the regulator's reference and later replies.
- The step's help says what a regulator can and cannot do, that it may take months, and that it is free.
- The step finishes with AI off.
- The complaint opens the regulator's own page from the shipped rows.
- A complaint cites the law the request was sent under. After a move out of Europe it is still offered, with the regulator for me to fill in. Risk: high (evidence)
- A blank left in a complaint, such as the regulator after a move out of Europe, is named before I send it.
- A complaint date after today or before the sent date is refused; the regulator reference has no length limit. An unsent complaint I edited keeps my edit.
- When my regulator takes complaints only in its own language, the complaint step says so, such as "This regulator takes complaints in Polish."
- The complaint as it was when I marked it sent is kept, with its regulator, and a later edit or a move does not change it. Risk: high (evidence)

### DR-14. Close a request

As an everyday user, I want to close a request when I have what I need or have given up, so that my list shows only what is open.

Acceptance:

- I close a request as done or as given up, with an optional note. A closed request leaves the counts of open requests and the late list.
- Its history stays, and I can open it from a closed filter.
- I can reopen a closed request. It goes back to the status it had.
- The step finishes with AI off.
- Reopening waits, and says why, while another open request of the same kind is with that company.

### DR-15. Check again later

As an everyday user, I want a reminder months after a deletion, so that I can check the data really went.

Acceptance:

- When I close an erasure request as done, I can set a check date, six months on by default, or none.
- From that date the overview lists the check as due. It does not notify me while the app is closed.
- The check offers a new access request to the same company, with my details filled in, so I can see what they still hold.
- I can move or drop the check.
- The step's help says that a company may keep some data by law, so an answer that still holds some is not always wrong.
- The step finishes with AI off.
- Reopening an erasure request keeps its check date. A check is offered for erasure in any letter, also one asking for more.
- Six months on from a month's last days clamps to the month's end, such as 28 February from 31 August.

## Records

### DR-16. Export my requests

As a user, I want my requests in a file, so that I have the record outside the app, for a complaint or for myself.

Acceptance:

- I can save every request, or one, to a file I choose: the company, what was asked, each letter as sent, each date and status, and my notes.
- It is a common format a spreadsheet opens. The plugin does not send it anywhere. Risk: high (privacy)
- The file has one row per request. Each row holds its letters as sent, and its history in date order.
- The step finishes with AI off.
- The export holds every field kept, with references, the check date, and the extension and late notes.
- A cell longer than a spreadsheet shows, 32,767 characters, is kept whole in the file.
- A cell starting with =, +, -, @, a tab, or a carriage return gets a leading ' so it never runs as a formula. Risk: high (outside input)
- The export has no byte order mark. An export that fails partway removes its partial file.

### DR-17. Remove a company or a request

As an everyday user, I want to remove a company or a request I no longer want on the list, so that the plugin keeps only what I chose.

Acceptance:

- I can remove one request, or a company with all its requests. Remove asks first and says what goes with it. Risk: high (irreversible)
- Removing deletes the plugin's copy of the letters, dates, details, and notes for what I removed. A letter I already sent is not unsent, and the help says so. Risk: high (irreversible)
- Deleting all of the plugin's data is the app's (APP-08).
- The step finishes with AI off.
- Removing a request keeps the company's details for its next letter; they go when the company goes.
- A company's reference stays when one of its requests is removed. Remove everything also clears the skip list of removed services (DR-05).
- Removing any company puts its domains on the skip list, wherever it came from. Risk: high (irreversible)
- A removed company with no domain, such as one typed with only a postal address, puts its name on the skip list.
- Removing a company puts all its domains on the skip list; one typed with an IP-literal email has its folded name there.

## Optional AI assistant

These stories apply only when AI is already on in app settings (APP-12). With AI off, none of their controls are shown, and nothing is locked. Turning AI off returns me to the same step with my work unchanged.

### DR-18. Ask whether a reply is complete

As an everyday user, I want to ask whether a company's reply answers what I asked, so that I know whether to push.

Acceptance:

- With AI off, DR-10's list of what a full answer contains is the whole check.
- With AI on, I can paste the reply's text or describe it. The answer names what in DR-10's list seems answered and what seems missing, and says it is a reading, not a ruling.
- The pasted text is used for that answer and not kept by the plugin. Risk: high (privacy)
- The answer does not tick the list or change the status. I do. Risk: high (outside input)
- The underlying step finishes with AI off.
- The assistant may be a cloud model chosen in app settings; the help then says what I ask leaves this machine.
- It is shown the kind, company, dates, status, and the pasted reply, never my name, account, or references, and its answer is not kept. Risk: high (privacy)
- My name, account, and references in pasted text go to the assistant as Reword's placeholders.
- A reply I paste or describe is never written to disk; it stays only in the open conversation. Risk: high (privacy)
- A paste stops at 8,000 characters, with a message. The conversation stays until the app quits; leaving a request clears only its topic.

### DR-19. Ask about my rights

As an everyday user, I want to ask about my rights and the step I am on in my own words, so that I understand before I act.

Acceptance:

- With AI off, the step help is the explanation.
- With AI on, a few suggested prompts are shown for the step, such as "What happens if they ignore me?" or "Can they charge me?". I can send one or type my own.
- The answer uses my law and the request on screen. It says it is not legal advice.
- The underlying step finishes with AI off.
- Nothing about the rights conversation is written to disk; the app's cloud note applies as everywhere. Risk: high (privacy)
- The rights conversation holds none of my name, account, references, notes, or letters. Risk: high (privacy)
- My name, account, or references typed into a rights question go as placeholders. With where I live not covered, the answer names no law. Risk: high (privacy)

### DR-20. Reword a letter

As an everyday user, I want help rewording a letter, so that it says what I need in my own tone or adds a detail.

Acceptance:

- With AI off, I edit the letter myself (DR-07).
- With AI on, I can ask for a change in my own words. Before it runs, a warning says that rewording can change what the letter asks for in law, and can drop a line the law needs. Risk: high (evidence)
- The reworded letter is shown beside mine. Nothing changes until I choose Use this. "Use the template" stays one click away.
- A reworded letter that no longer names what I chose in DR-06, or no longer names the deadline, says so before I send it. Risk: high (evidence)
- The underlying step finishes with AI off.
- A letter still names what I chose when it keeps the kind of request, the article, and the due date. The same warning applies to my own edits.
- My name, account, and references go to the assistant as placeholders, and come back filled in. Risk: high (privacy)
- A reworded letter that drops, alters, or adds a placeholder says which detail, beside the rights check.
- A reword request stops at 8,000 characters. A correction in the letter goes as written. My own placeholder-shaped text is left alone, and a placeholder that comes back twice is filled both times.

