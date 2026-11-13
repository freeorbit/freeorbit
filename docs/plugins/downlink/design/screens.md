# Downlink screens

Frames in [docs/design/frames/downlink](../../../design/frames/downlink), drawn to the [design system](../../../design/design-system.md). Each one is 1280 by 800, with the app shell on the left, Uplink and Downlink installed, and Downlink highlighted. AI is off unless the frame name ends in `-ai`. See [design frames](../../../design/frames.md). The rendered PNGs are in [docs/design/review/downlink](../../../design/review/downlink). The [storyboard](../../../design/review/downlink/storyboard.md) shows the PNGs in the order of this list.

Each row's Reach names the scenario and the app-testing steps that open the same state, for the frame check at chunk end. "none" says why nothing reaches it yet.

The plugin opens on an overview of four blocks (Prepare, Ask, Wait, Follow up). The late and due-soon requests sit above them.

- **Prepare** is a part page with two steps on the left, Where you live and Companies.
- **Ask, Wait, and Follow up** all open one Requests page, shaped like Uplink's Accounts.
  - The companies are on the left, grouped by block, and the open request is on the right.
  - The request shows its path (Ask, Send, Wait, Follow up), each stage with its status, and the open stage below it.
  - A block on the overview opens the page filtered to that block.
- **Help.** Every step and the overview have a step help strip (APP-23) with Hide.

The frames show one journey on 4 Nov 2026: Sam Rivera, living in the Netherlands, with 14 companies, 11 of them sent from Uplink. The companies are made up, on `.example` domains. The regulator is the real one for the Netherlands.

## Overview

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-overview-start` | DR-01, APP-09 | `downlink-fresh › go #/plugins/downlink` | Nothing started.<br>• "About this plugin": the four rights, letters written and dates kept<br>• The user sends each letter, and data stays on this computer<br>• Prepare is suggested next, with "Say where you live"<br>• Ask needs a company and links to Prepare<br>• Wait and Follow up say when they start |
| `dr-overview` | DR-01 | `downlink-wait-mixed › go #/plugins/downlink` | A running journey; the lead names the count, the law, and the country.<br>• "Late and due soon": Brightcart late 6 days, Halcyon Gym due in 5<br>• Prepare done: the Netherlands, 14 companies, 11 from Uplink<br>• Ask: 3 not sent, one needing a contact<br>• Wait: 5, with next due dates, one waiting on the user's ID<br>• Follow up suggested, with "Remind Brightcart"<br>• Kestrel Bank answered in part; 4 closed, a check due 12 Jan |

## Prepare

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-prepare` | DR-02 | `downlink-residence-set › go #/plugins/downlink/prepare › click "Where you live"` | Prepare, with Where you live open.<br>• Help: the law depends on where the user lives<br>• Whether it reaches a company outside Europe is the company's to answer<br>• Form: country, the law, the deadline and extension rules, the regulator<br>• "Use the Netherlands"; a letter already sent keeps its law |
| `dr-prepare-germany` | DR-02 | `downlink-residence-germany › go #/plugins/downlink/prepare › click "Where you live"` | Where you live with Germany picked.<br>• A State select follows the country<br>• Each German state has its own regulator for companies<br>• The regulator is Bavaria's, and "Use Germany, Bavaria" |
| `dr-prepare-country-open` | DR-02 | `downlink-residence-set › go #/plugins/downlink/prepare › click "Where you live" › click Country` | The Country list open.<br>• "Search countries" at the top<br>• Groups: "Covered: GDPR", "Covered: UK GDPR", then "Other countries"<br>• Each A to Z, scrolling under the field |
| `dr-prepare-country-search` | DR-02 | `downlink-residence-set › go #/plugins/downlink/prepare › click "Where you live" › click Country › type "Search countries" ger` | The same with "ger" typed.<br>• Germany under Covered: GDPR<br>• Algeria, Niger, and Nigeria under Other countries<br>• A group with no match is hidden |
| `dr-prepare-not-covered` | DR-02 | `downlink-residence-uncovered › go #/plugins/downlink/prepare` | The same with Canada picked.<br>• Canada is not covered in this version, and its law differs<br>• Records can still be kept by hand, with no due date or complaint<br>• "Keep records by hand" and "Pick another country" |
| `dr-prepare-companies` | DR-03, DR-05 | `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › type "Search the list of companies" stream` | Companies open, with a search for "stream".<br>• Help: where the list comes from, that it may be out of date<br>• The company's privacy policy has the last word<br>• Rows: one listed, one picked, one the law may not reach, one post-only<br>• Each row has its contact and checked date<br>• "Add 1 company", "Add one that is not listed", and the last Uplink import |
| `dr-prepare-companies-list` | DR-03, DR-04 | `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies` | Companies with the search empty.<br>• "Your list": each company with its contact and where it came from<br>• The one the user added has Edit and Remove<br>• Remove opens `dr-confirm-remove` |
| `dr-prepare-add` | DR-04 | `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › click "Add one that is not listed" › type Name "Halcyon Gym" › type "Privacy email" "privacy at halcyongym"` | Add a company.<br>• Help: where a privacy contact is usually found<br>• Name, privacy email, web form, and postal address; at least one of three<br>• The email "privacy at halcyongym" has the stronger border and an example line<br>• "Add Halcyon Gym" is dimmed until fixed |
| `dr-prepare-from-uplink` | DR-05 | `downlink-handover-received › go #/plugins/downlink/prepare › click Companies` | After a hand-over; the help and search stay at the top.<br>• 11 services arrived from Uplink on 4 Nov; 2 were already there<br>• Matched ones show the list's contact and "From Uplink"<br>• Three have no contact, each with "Add a contact"; one has no domain<br>• A letter needs a contact, and Downlink did not read Uplink<br>• The user's other companies follow under Your list |

## Ask and send

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-ask` | DR-06 | `downlink-companies-picked › go #/plugins/downlink/requests` | Requests, Streamly open at Ask.<br>• List grouped Follow up, Wait, Ask, each row with its ask and status<br>• Help: the four rights, their articles, and why a copy comes first<br>• Four checkboxes, each with what it gets and does not<br>• A copy ticked and "Suggested first"; Correction ticked, with its field<br>• "Write the letter", and Export in the toolbar (DR-16) |
| `dr-requests-letter` | DR-07 | `downlink-letter-drafted › go #/plugins/downlink/requests › click "Bright Kettle"` | Streamly's letter.<br>• Help: the template is the law's wording, asks little, and needs no reason<br>• Name, the address used with them, and an optional reference<br>• The letter, "Edited by you", with "Use the template"<br>• The customer number is blank, and the user can send without it<br>• "Next: send it" |
| `dr-requests-letter-offer` | DR-07 | `downlink-letter-offered › go #/plugins/downlink/requests › click Streamly` | Streamly's letter, the first to this company.<br>• Name and address are empty<br>• One line offers the details used with Brightcart, with Use them<br>• Nothing is filled until chosen; the letter shows blanks in brackets |
| `dr-requests-letter-by-hand` | DR-02, DR-07 | `downlink-by-hand › go #/plugins/downlink/requests › click Streamly` | A request kept by hand, for someone in Switzerland, with a By hand pill.<br>• Help: no template and no deadline<br>• An empty letter to write or paste<br>• No due date or complaint follows |
| `dr-requests-send` | DR-08 | `downlink-letter-drafted › go #/plugins/downlink/requests › click "Bright Kettle" › click "Next: send it"` | Hearthome Insurance at Send.<br>• Help: Downlink never sends, so keep any receipt<br>• Email: Copy the letter, Open as a draft; web form: Open the form<br>• Post: Save the letter<br>• "Did you send it?": the date, the due date that follows, "Mark sent"<br>• With several ways, a row asks which, since post moves the due date |

## Wait

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-wait` | DR-09, DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait"` | Northwind Air at Wait.<br>• Help: the deadline and the extension rule<br>• The due date, days left, the rule in words, and "Change the dates"<br>• The dated progress timeline, the next step a hollow dot<br>• "Mark what Northwind did": five kinds of mark<br>• "Close the request" |
| `dr-requests-mark` | DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait" › click "Claimed more time"` | Northwind Air at Wait, with "Claimed more time" pressed.<br>• A form: the day, and the new due date they gave<br>• A note that the law allows until 18 Jan 2027<br>• Their reason or a note; Save and Cancel<br>• Every kind of mark uses this layout with its own field |
| `dr-requests-dates` | DR-08, DR-09 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait" › click "Change the dates"` | Northwind Air with "Change the dates" open.<br>• Sent on, and they got it on<br>• Post counts from the day it arrived<br>• The due date that follows; Save and Cancel |
| `dr-requests-answered` | DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Kestrel Bank" › click "Go to Wait"` | Kestrel Bank, answered in part.<br>• Help: what a full answer holds; Downlink keeps only ticks and a note<br>• The six things, three ticked<br>• Three missing: a reminder can name them, or a complaint<br>• "Write a reminder" and "Close as done" |
| `dr-requests-id` | DR-11 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Lumen Ferry"` | Lumen Ferry, waiting on the user's ID.<br>• Help: when a company may ask, the paused deadline, what is enough<br>• The history quotes the request for a passport<br>• "I sent proof" with a date and the new due date<br>• "This asks for too much" with "Write that reply"<br>• Downlink never asks for, keeps, or attaches an ID document |
| `dr-requests-id-reply` | DR-11 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Lumen Ferry" › click "Write that reply"` | Lumen Ferry after "This asks for too much".<br>• "I sent proof" folds to one button<br>• The reply: a reply from the account's address should be enough<br>• Copy the reply, Open as a draft, and Mark reply sent |
| `dr-requests-extended` | DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Parcelwise` | Parcelwise, extended; the company claimed until 15 Feb.<br>• The due date shows 5 Jan, the most the law allows<br>• Their date is kept in the history<br>• A busy period is not usually a reason, with "Write a reminder" |

## Follow up

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-reminder` | DR-12 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Brightcart"` | Brightcart, late 6 days, at Follow up.<br>• Help: a reminder is optional and does not move the deadline<br>• A complaint follows in about two weeks<br>• The history marks it late<br>• The reminder with dates filled in, Copy, Open as a draft<br>• "Mark reminder sent" and "Complain now instead" |
| `dr-requests-complaint` | DR-13 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Brightcart" › click "Complain now instead"` | Brightcart, complaint.<br>• Help: what the regulator can do, that it is free and slow<br>• The complaint to the Autoriteit Persoonsgegevens, with each date<br>• What to attach: the request, kept by Downlink; no reminder or reply<br>• Copy, "Open the complaint page", and "Mark complaint sent" |

## Close and remove

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-close` | DR-14, DR-15 | `downlink-closed-check-due › go #/plugins/downlink/requests › click "All open" › click "Closed" › click "Orbit Mobile" › click "Reopen" › click "Close as done"` | Dialog over Requests: close the request to Halcyon Gym.<br>• Done or given up, and a note<br>• For a deletion, "Check again later": 6 months, Pick a date, or No check |
| `dr-requests-closed` | DR-14, DR-15, DR-17 | `downlink-closed-check-due › go #/plugins/downlink/requests › click "All open" › click "Closed" › click "Orbit Mobile"` | The list filtered to Closed: done, done with a check, given up.<br>• Orbit Mobile, closed as done after a deletion<br>• The history quotes what they kept by law<br>• "Check again on 12 Jan 2027" with Change and Drop it<br>• The overview lists it from that day, with no notification<br>• "Ask for a copy now", Reopen, and Remove in danger red |
| `dr-confirm-remove` | DR-17 | `downlink-closed-check-due › go #/plugins/downlink/requests › click "All open" › click "Closed" › click "Orbit Mobile" › click "Remove"` | Dialog: remove Orbit Mobile.<br>• What is deleted from Freeorbit; older backups still hold it<br>• A sent letter is not unsent, and the company is not contacted<br>• Export first, Keep it, and Remove<br>• It opens from every request panel and from Your list |

## With the assistant

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-reply-ai` | DR-18 | `downlink-model › go #/plugins/downlink/requests › click "Kestrel Bank" › click "Go to Wait" › click "Is it complete?" › type "Paste a reply or ask about it" "Attached is a PDF of your account data. We use it to run your account and meet our legal duties. You can complain to the AP." › click Ask in "Runs on this computer. Nothing is sent anywhere." › until "Seems missing"` | Kestrel Bank, answered in part, with the assistant open.<br>• The list narrows, each status under its name<br>• "Is it complete?" beside What came; the user pasted the reply<br>• The answer names what seems answered and what seems missing<br>• It is a reading: ticks unchanged, text not kept |
| `dr-requests-rights-ai` | DR-19 | `downlink-model › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait" › click Ask › click "Can they charge me for this?" › until "a fee would not usually be allowed"` | Northwind Air at Wait, with the assistant open.<br>• Two suggested prompts for the step<br>• The user asked whether a fee is allowed<br>• The answer uses the GDPR and this request, and is not legal advice |
| `dr-requests-letter-ai` | DR-20 | `downlink-model › go #/plugins/downlink/requests › click Streamly › click Hide › click Reword › type "Ask for a change" "Make it friendlier, it's a small company" › click Ask in "Runs on this computer. Nothing is sent anywhere." › until "Keep mine"` | Streamly's letter, reworded.<br>• The panel warns rewording can change what the letter asks in law<br>• The reworded letter sits above the user's own<br>• A line says it still names both requests and the deadline<br>• "Use this", "Keep mine", and "Use the template" |

The rights Ask is drawn only on Wait, in the due box. On Ask, the letter, Send, and Follow up it sits under the step's help, with that step's two prompts (D-DR-001). The controls show on `downlink-ai-on`, which has the assistant on and no model, so the panel asks for one.

## Elsewhere

Shown in other areas:

- APP-37, GM-33, and the start of DR-05: `app-handover` in the [app screens](../../../app/design/screens.md), and `gm-accounts-send` in the [Uplink screens](../../uplink/design/screens.md).
- DR-16, Export: the button in the Requests toolbar saves every request, then the system save dialog. "Export first" in `dr-confirm-remove` saves only what is about to go. No frame of its own.

Not drawn: the overview at the narrow breakpoint (the blocks stack, as Uplink's do).

## Screens with no frame

Test states that no frame draws, checked for faults: anything cut off, squeezed, or out of view. Each is compared with its last accepted pictures, since there is no frame to compare with.

| Screen | Reach | What it shows |
| --- | --- | --- |
| `downlink-sent-waiting` | `downlink-sent-waiting › go #/plugins/downlink/requests` | The UK, with one access request sent by email on 20 Apr 2026, due 20 May 2026 (sent-waiting). |
| `downlink-deadlines` | `downlink-deadlines › go #/plugins/downlink/requests` | Six deadline rows from D8, under GDPR (Bavaria) and one under UK GDPR (deadline-fixtures-loaded). |
| `downlink-ai-on` | `downlink-ai-on › go #/plugins/downlink/requests › click "Kestrel Bank" › click "Go to Wait"` | Kestrel Bank answered in part, with the assistant on and no model: "Is it complete?" beside What came, and Ask under the step's help (D16). |
| `downlink-ai-on-letter` | `downlink-ai-on › go #/plugins/downlink/requests › click "Streamly"` | Streamly's unsent letter for a copy and erasure, with Reword beside the letter and Ask under the help (D16). |
| `downlink-history-paths` | `downlink-history-paths › go #/plugins/downlink/requests` | Nine requests from D9, each walked through one event path (history-paths-loaded). |
| `downlink-mixed-overview` | `downlink-mixed-overview › go #/plugins/downlink` | The overview with twelve requests from D12: late, due within seven days, not sent, waiting on ID, and closed (due-within-seven-days). |
| `downlink-export-ready` | `downlink-export-ready › go #/plugins/downlink/requests` | Thirteen export rows from D13, with quotes, formula prefixes, scripts, and long letters (export-ready). |
| `downlink-remove-ready` | `downlink-remove-ready › go #/plugins/downlink/requests` | Bright Kettle with three requests and Lumen Grocer with one, from D14 (remove-ready). |
| `downlink-reminder-sent` | `downlink-reminder-sent › go #/plugins/downlink/requests › click Brightcart` | The UK. Brightcart answered in part, with a reminder sent 27 Apr 2026, 17 days before today, so it opens at the complaint (reminder-sent-two-weeks). |
| `downlink-complaint-sent` | `downlink-complaint-sent › go #/plugins/downlink/requests › click Brightcart` | As downlink-reminder-sent, with the complaint marked sent on 12 May 2026 and reference TEST-REG-20417: Wait shows "Complaint sent" with "The regulator replied" (complaint-sent). |
| `downlink-lives-gb` | `downlink-lives-gb › go #/plugins/downlink` | Rhea Marlow (p-uk) lives in the United Kingdom, under UK GDPR and the ICO. No companies yet. (38f). |
| `downlink-lives-de-by` | `downlink-lives-de-by › go #/plugins/downlink` | Małgorzata Kühn-Wiśniewska (p-eu) lives in Germany, Bavaria, under GDPR. No companies yet. (38f). |
| `downlink-lives-no` | `downlink-lives-no › go #/plugins/downlink` | Ingrid Ødegård (p-eea) lives in Norway, under GDPR as an EEA country. No companies yet. (38f). |
| `downlink-lives-ch` | `downlink-lives-ch › go #/plugins/downlink` | Lukas Brändli (p-out) lives in Switzerland, which this version does not cover. No companies yet. (38f). |
| `downlink-ch-hand-kept` | `downlink-ch-hand-kept › go #/plugins/downlink/requests` | From downlink-lives-ch: Moss & Pike typed by hand, with one access request kept by hand and sent 20 Apr 2026, with no due date. (38f). |
| `downlink-four-not-sent` | `downlink-four-not-sent › go #/plugins/downlink/requests` | From downlink-lives-gb: Bright Kettle, Larkspur Rail, and Hollin & Daughters with the test list's contacts, and Moss & Pike typed by hand, each Not sent. (38f). |
| `downlink-one-sent-gb` | `downlink-one-sent-gb › go #/plugins/downlink/requests` | From downlink-four-not-sent: an access request to Bright Kettle sent by email on 20 Apr 2026, due 20 May 2026, its letter as sent carrying DLCANARY-SH-1. (38f). |
| `downlink-small-mix` | `downlink-small-mix › go #/plugins/downlink` | The small profile for p-uk from seed 4417: 12 companies, 16 requests, about 60 events, spread by status, late, kind, and channel. (38f). |
| `downlink-medium-mix` | `downlink-medium-mix › go #/plugins/downlink` | The medium profile for p-uk from seed 4417: 60 companies, a quarter from Uplink, 90 requests, about 450 events. (38f). |
| `downlink-large-mix` | `downlink-large-mix › go #/plugins/downlink` | The large profile for p-uk from seed 4417: 500 companies, 1,200 requests, about 10,000 events, letters up to 20,000 characters. (38f). |
| `downlink-gb-in-flight` | `downlink-gb-in-flight › go #/plugins/downlink/requests` | From downlink-four-not-sent with Quillon Bank (38f):<br>• Bright Kettle late, Larkspur Rail extended to 2 Jun<br>• Hollin & Daughters refused, Quillon Bank answered in part and late<br>• Moss & Pike's objection acknowledged |
| `downlink-gb-closed-set` | `downlink-gb-closed-set › go #/plugins/downlink/requests` | From downlink-gb-in-flight: Netflix's erasure closed done with its check due today, Tamarind Outfitters closed done with a check on 3 Aug, and Ostrava Lamps given up while sent. (38f). |
| `downlink-overview-window` | `downlink-overview-window › go #/plugins/downlink` | W1 to W9 of D18: one late, two due within seven days, one just outside, refused, answered in full, closed, waiting on ID, and one Not sent. (38f). |
| `downlink-overview-ladder` | `downlink-overview-ladder › go #/plugins/downlink` | Four next-step candidates: Larkspur Rail late, Quillon Bank's erasure check due today, Bright Kettle due 20 May, and Hollin & Daughters Not sent. (38f). |
| `downlink-overview-ties` | `downlink-overview-ties › go #/plugins/downlink` | Three late requests: Larkspur Rail and Fjordlys both due 8 May, and Quillon Bank due 11 May. (38f). |
| `downlink-overview-went-late` | `downlink-overview-went-late › go #/plugins/downlink` | One Bright Kettle access request sent 20 Apr 2026, due 20 May, nothing since. Opened on 14 May; open it again on 21 May to see it late. (38f). |
| `downlink-de-by-sent` | `downlink-de-by-sent › go #/plugins/downlink/requests` | From downlink-lives-de-by: an access request to Bücherwurm sent by email on 20 Apr 2026 under GDPR, and a Not sent access request to Bright Kettle. (38f). |
| `downlink-hand-sent` | `downlink-hand-sent › go #/plugins/downlink/requests` | From downlink-four-not-sent: an access request to Moss & Pike, typed by hand, sent by email on 20 Apr 2026, its letter as sent carrying DLCANARY-D21-1. (38f). |
| `downlink-where-mixed-letters` | `downlink-where-mixed-letters › go #/plugins/downlink/requests` | From downlink-one-sent-gb: Larkspur Rail's access letter drafted and unedited, and Hollin & Daughters' letter edited, holding DLCANARY-D19-2. (38f). |
| `downlink-handover-once` | `downlink-handover-once › go #/plugins/downlink/requests` | From downlink-four-not-sent: P1's eight services from Uplink delivered on 14 May 2026 and received; Fennimore Games asks for a contact. (38f). |
| `downlink-handover-removed` | `downlink-handover-removed › go #/plugins/downlink/requests` | From downlink-handover-once: Fennimore Games removed. Today is 21 May 2026, the day P2 arrives. (38f). |
| `downlink-handover-no-uplink` | `downlink-handover-no-uplink › go #/plugins/downlink` | From downlink-lives-gb, with Uplink not installed: nothing about Uplink is offered. (38f). |
| `downlink-ask-four-drafted` | `downlink-ask-four-drafted › go #/plugins/downlink/requests` | From downlink-four-not-sent with Quillon Bank: each of the five has an access letter drafted with Rhea's details. Nothing sent. (38f). |
| `downlink-ask-details-kept` | `downlink-ask-details-kept › go #/plugins/downlink/requests` | From downlink-one-sent-gb: Rhea's name, rhea.marlow+shop@example.com, and TEST-RM-0417 kept for Bright Kettle. Larkspur Rail's access letter is open, its details blank. (38f). |
| `downlink-ask-moved-de-by` | `downlink-ask-moved-de-by › go #/plugins/downlink/requests` | From downlink-one-sent-gb: the other three letters drafted, Larkspur Rail's with an edit carrying DLCANARY-D23-5, then where I live changed to Germany, Bavaria. (38f). |
| `downlink-wait-larkspur-sent` | `downlink-wait-larkspur-sent › go #/plugins/downlink/requests` | From downlink-ask-four-drafted: Larkspur Rail's access sent by form on 2 Mar 2026, due 2 Apr, nothing since, so late. (38f). |
| `downlink-wait-proof-asked` | `downlink-wait-proof-asked › go #/plugins/downlink/requests` | From downlink-one-sent-gb: Bright Kettle asked for ID on 27 Apr 2026, recorded that day. The deadline is paused. (38f). |
| `downlink-wait-proof-pushback` | `downlink-wait-proof-pushback › go #/plugins/downlink/requests` | As downlink-wait-proof-asked, the ask noted as SYNTHETIC: asked for a passport scan DLCANARY-D27-1, so the reply that it goes too far is offered. (38f). |
| `downlink-wait-de-by-sent` | `downlink-wait-de-by-sent › go #/plugins/downlink/requests` | From downlink-lives-de-by: Bücherwurm picked, an access request sent by email on 20 Apr 2026 under GDPR. (38f). |
| `downlink-wait-no-sent` | `downlink-wait-no-sent › go #/plugins/downlink/requests` | From downlink-lives-no: Fjordlys picked, an access request sent by email on 20 Apr 2026 under GDPR as an EEA country. (38f). |
| `downlink-fu-reminded-day14` | `downlink-fu-reminded-day14 › go #/plugins/downlink/requests` | From downlink-gb-in-flight (38f):<br>• a reminder to Bright Kettle sent 30 Apr 2026, so today is day 14<br>• one to Quillon Bank naming its four missing items, sent 1 May, day 13 |
| `downlink-fu-complaint-sent` | `downlink-fu-complaint-sent › go #/plugins/downlink/requests` | From downlink-gb-in-flight: a complaint about Hollin & Daughters' refusal sent to the ICO on 6 May 2026, reference TEST-REG-0001. (38f). |
| `downlink-fu-erasure-answered` | `downlink-fu-erasure-answered › go #/plugins/downlink/requests` | From downlink-gb-in-flight: Fjordlys picked, an erasure sent by email on 1 Apr 2026 and answered in full on 12 May, not closed. (38f). |
| `downlink-rec-long-letters` | `downlink-rec-long-letters › go #/plugins/downlink/requests` | From downlink-gb-in-flight: Bright Kettle's letter as sent is 20,000 characters, with a reminder and a complaint of 8,000 each, 36,000 in all. (38f). |
| `downlink-rec-remove-canaries` | `downlink-rec-remove-canaries › go #/plugins/downlink/requests` | From downlink-medium-mix: Quillon Bank holds an access answered in part and an erasure sent, with DLCANARY-D31-1 to -12 in its details, reference, letters, and notes. (38f). |
| `downlink-ai-off-no-model` | `downlink-ai-off-no-model › go #/plugins/downlink/requests` | From downlink-gb-in-flight: the assistant off in app settings and no model downloaded. Quillon Bank's details carry DLCANARY-D32-2 to -4. (38f). |
| `downlink-ai-on-local` | `downlink-ai-on-local › go #/plugins/downlink/requests` | From downlink-gb-in-flight: the assistant on, with a local model played by the stand-in. (38f). |
| `downlink-ai-on-cloud` | `downlink-ai-on-cloud › go #/plugins/downlink/requests` | From downlink-gb-in-flight: the assistant on, with a cloud model chosen in settings, played by the stand-in on this computer. (38f). |
| `downlink-ai-on-drafted` | `downlink-ai-on-drafted › go #/plugins/downlink/requests` | From downlink-ask-four-drafted with the assistant on: Bright Kettle's details read Rhea Marlow DLCANARY-D34-1, rhea.marlow+DLCANARY-D34-2@example.com, and TEST-REF-DLCANARY-D34-3. (38f). |
