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
| `dr-overview-start` | DR-01, APP-09 | `downlink-fresh › go #/plugins/downlink` | Nothing started. "About this plugin" names the four rights, says Downlink writes each request and keeps its dates, that the user sends each letter, and that the data stays on this computer. Prepare is the suggested next block, with "Say where you live" as the accent button. Ask says it needs a company and links to Prepare. Wait and Follow up say when they start. |
| `dr-overview` | DR-01 | `downlink-wait-mixed › go #/plugins/downlink` | A running journey. The lead names the count, the law, and the country. "Late and due soon" lists Brightcart, late 6 days, and Halcyon Gym, due in 5 days, each with Open, and today's date. Prepare is done (the Netherlands, 14 companies, 11 from Uplink). Ask has 3 not sent, one needing a contact. Wait has 5, with the next due dates and one waiting on the user's ID. Follow up is the suggested next block, because Brightcart is late, with "Remind Brightcart" as the accent button, Kestrel Bank answered in part, and 4 closed with a check due 12 Jan. |

## Prepare

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-prepare` | DR-02 | `downlink-residence-set › go #/plugins/downlink/prepare › click "Where you live"` | Prepare, Where you live open. The help says the law depends on where the user lives and that whether it reaches a company outside Europe is the company's to answer. A form: country (the Netherlands), the law (GDPR), the deadline rule in words with the extension rule under it, and the regulator. "Use the Netherlands", and a line that a letter already sent keeps its law. |
| `dr-prepare-germany` | DR-02 | `downlink-residence-germany › go #/plugins/downlink/prepare › click "Where you live"` | Where you live with Germany picked. A State select follows the country, with a line that each German state has its own regulator for companies. The regulator is that state's (Bavaria). "Use Germany, Bavaria". |
| `dr-prepare-country-open` | DR-02 | `downlink-residence-set › go #/plugins/downlink/prepare › click "Where you live" › click Country` | The Country list open. A search field at the top, "Search countries", then the countries in groups: one per law, "Covered: GDPR" and "Covered: UK GDPR", then "Other countries", each A to Z. The list scrolls under the field. |
| `dr-prepare-country-search` | DR-02 | `downlink-residence-set › go #/plugins/downlink/prepare › click "Where you live" › click Country › type "Search countries" ger` | The same with "ger" typed. Only matching countries stay, under their groups: Germany under Covered: GDPR, then Algeria, Niger, and Nigeria under Other countries. A group with no match is hidden. |
| `dr-prepare-not-covered` | DR-02 | `downlink-residence-uncovered › go #/plugins/downlink/prepare` | The same with Canada picked. A box says Canada is not covered in this version, that its law differs and Downlink does not pretend it is the same, and that records can still be kept by hand with no due date and no complaint. "Keep records by hand" and "Pick another country". |
| `dr-prepare-companies` | DR-03, DR-05 | `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › type "Search the list of companies" stream` | Companies open. The help says where the list comes from, that it may be out of date, and that the company's privacy policy has the last word. A search for "stream": a company already on the list, one picked, one whose entry says the law may not reach it, and one reachable only by post. Each row has its contact and the date it was checked. "Add 1 company", "Add one that is not listed", and when services last came from Uplink. |
| `dr-prepare-companies-list` | DR-03, DR-04 | `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies` | Companies with the search empty. "Your list" shows each company on the list with its contact and where it came from. The one the user added says so, with Edit and Remove. Remove opens `dr-confirm-remove`. |
| `dr-prepare-add` | DR-04 | `downlink-companies-picked › go #/plugins/downlink/prepare › click Companies › click "Add one that is not listed" › type Name "Halcyon Gym" › type "Privacy email" "privacy at halcyongym"` | Add a company. The help says where a privacy contact is usually found. Name, privacy email, web form, and postal address, with "At least one of the three". The email holds "privacy at halcyongym" with the stronger border and a "!" line giving an example. "Add Halcyon Gym" is dimmed until it is fixed. |
| `dr-prepare-from-uplink` | DR-05 | `downlink-handover-received › go #/plugins/downlink/prepare › click Companies` | After a hand-over. The help strip and the search stay at the top. A line says 11 services arrived from Uplink on 4 Nov, names and domains only, and 2 were already there. The matched ones, with the contact from the list, and "From Uplink" on each. Three with no contact, each with "Add a contact": one the user added in Uplink has no domain. A line says a letter needs a contact, and that Downlink did not read Uplink. The user's other companies follow under Your list. |

## Ask and send

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-ask` | DR-06 | `downlink-companies-picked › go #/plugins/downlink/requests` | Requests, Streamly open at Ask. The list on the left is grouped Follow up, Wait, Ask, each row with what was asked and its status. The help names the four rights and their articles, and why a copy comes first. Four choices with checkboxes, each with what it gets and what it does not. A copy is ticked and marked "Suggested first". Correction is ticked, with its text field. "Write the letter". Export sits in the toolbar for DR-16. |
| `dr-requests-letter` | DR-07 | `downlink-letter-drafted › go #/plugins/downlink/requests › click "Bright Kettle"` | Streamly's letter. The help says the template is the wording the law asks for, asks only what the company needs, and needs no reason. Name, the address used with them, and an optional reference that says to add only what the company already has. The letter, marked "Edited by you", with "Use the template". The foot says the customer number is still blank and the user can send without it. "Next: send it". |
| `dr-requests-letter-offer` | DR-07 | `downlink-letter-offered › go #/plugins/downlink/requests › click Streamly` | Streamly's letter, the first to this company. Name and address are empty, and one line above them offers the details used with Brightcart, with Use them. Nothing is filled until the user chooses it. The letter shows the blanks in brackets. |
| `dr-requests-letter-by-hand` | DR-02, DR-07 | `downlink-by-hand › go #/plugins/downlink/requests › click Streamly` | A request kept by hand, for someone in Switzerland. The pill says By hand. The help says there is no template and no deadline. An empty letter to write or paste, and a line that no due date or complaint follows. |
| `dr-requests-send` | DR-08 | `downlink-letter-drafted › go #/plugins/downlink/requests › click "Bright Kettle" › click "Next: send it"` | Hearthome Insurance at Send. The help says Downlink never sends and to keep any receipt. The company's three ways, each with its own buttons: email (Copy the letter, Open as a draft), web form (Open the form), and post (Save the letter). "Did you send it?" with the date, today by default, the due date that follows, and "Mark sent". When the company takes more than one way, a row under the date asks which, because post moves the due date (accepted 2026-11-05). |

## Wait

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-wait` | DR-09, DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait"` | Northwind Air at Wait. The help says the deadline and the extension rule. The due date, the days left, the rule in words, and "Change the dates". The progress timeline, dated, with the next step as a hollow dot. "Mark what Northwind did": acknowledged, asked for my ID, claimed more time, answered, refused. "Close the request". |
| `dr-requests-mark` | DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait" › click "Claimed more time"` | Northwind Air at Wait, with "Claimed more time" pressed. A form under the buttons: the day, the new due date they gave with a note that the law allows until 18 Jan 2027, and their reason or a note. Save and Cancel. Every kind of mark uses this layout with its own field. |
| `dr-requests-dates` | DR-08, DR-09 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait" › click "Change the dates"` | Northwind Air with "Change the dates" open: sent on, and they got it on, with a note that post counts from the day it arrived. The due date that follows. Save and Cancel. |
| `dr-requests-answered` | DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Kestrel Bank" › click "Go to Wait"` | Kestrel Bank, answered in part. The help says what a full answer contains and that Downlink keeps only the ticks and the note. The six things, three ticked. A box says three are missing, that a reminder can name them and a complaint is possible, with "Write a reminder". "Close as done". |
| `dr-requests-id` | DR-11 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Lumen Ferry"` | Lumen Ferry, waiting on the user's ID. The help says when a company may ask, that the deadline pauses, and what is usually enough. The history quotes the request for a passport. A line says the deadline is paused. "I sent proof" with a date and the new due date, and "This asks for too much" with "Write that reply". A line says Downlink never asks for, keeps, or attaches an ID document. |
| `dr-requests-id-reply` | DR-11 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Lumen Ferry" › click "Write that reply"` | Lumen Ferry after "This asks for too much". "I sent proof" folds to one button, and the reply opens in full: a short letter saying a reply from the account's address should be enough, Copy the reply, Open as a draft, and Mark reply sent, which adds it to the progress. |
| `dr-requests-extended` | DR-10 | `downlink-wait-mixed › go #/plugins/downlink/requests › click Parcelwise` | Parcelwise, extended. The company claimed until 15 Feb. The due date shows 5 Jan, the most the law allows, and says their date is kept in the history. A box says a busy period is not usually a reason the law accepts, with "Write a reminder". |

## Follow up

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-reminder` | DR-12 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Brightcart"` | Brightcart, late 6 days, at Follow up. The help says a reminder is not required, does not move the deadline, and a complaint follows in about two weeks. The history marks it late. The reminder letter with the dates filled in, Copy, Open as a draft, "Mark reminder sent", and "Complain now instead". |
| `dr-requests-complaint` | DR-13 | `downlink-wait-mixed › go #/plugins/downlink/requests › click "Brightcart" › click "Complain now instead"` | Brightcart, complaint. The help says what the regulator can and cannot do, that it is free, and may take months. The complaint to the Autoriteit Persoonsgegevens with each date. What the regulator usually wants attached: the request, which Downlink kept, no reminder (not required), and no reply. Copy, "Open the complaint page", and "Mark complaint sent". |

## Close and remove

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-close` | DR-14, DR-15 | `downlink-closed-check-due › go #/plugins/downlink/requests › click "All open" › click "Closed" › click "Orbit Mobile" › click "Reopen" › click "Close as done"` | Dialog over Requests. Close the request to Halcyon Gym: done or given up, a note, and, because it was a deletion, "Check again later" with In 6 months (4 May 2027), Pick a date, or No check. |
| `dr-requests-closed` | DR-14, DR-15, DR-17 | `downlink-closed-check-due › go #/plugins/downlink/requests › click "All open" › click "Closed" › click "Orbit Mobile"` | The list filtered to Closed: done, done with a check, and given up. Orbit Mobile open, closed as done after a deletion. Its history quotes what they kept by law. "Check again on 12 Jan 2027" with Change and Drop it, a line that the overview lists it from that day and the app does not notify while closed, and "Ask for a copy now". Reopen, and Remove in the danger color. |
| `dr-confirm-remove` | DR-17 | `downlink-closed-check-due › go #/plugins/downlink/requests › click "All open" › click "Closed" › click "Orbit Mobile" › click "Remove"` | Dialog. Remove Orbit Mobile: what is deleted from Freeorbit, that backups made before today still hold it, that a sent letter is not unsent and the company is not contacted. Export first, Keep it, and Remove. The same dialog opens from Remove on every request panel and on Your list in Companies. |

## With the assistant

| Frame | Stories | Reach | What it shows |
| --- | --- | --- | --- |
| `dr-requests-reply-ai` | DR-18 | `downlink-model › go #/plugins/downlink/requests › click "Kestrel Bank" › click "Go to Wait" › click "Is it complete?" › type "Paste a reply or ask about it" "Attached is a PDF of your account data. We use it to run your account and meet our legal duties. You can complain to the AP." › click Ask in "Runs on this computer. Nothing is sent anywhere." › until "Seems missing"` | Kestrel Bank, answered in part, with the assistant open. The list narrows and puts each status under its name. "Is it complete?" sits beside What came. The user pasted the reply. The answer names what seems answered and what seems missing, and says it is a reading, the ticks are not changed, and the text is not kept. |
| `dr-requests-rights-ai` | DR-19 | `downlink-model › go #/plugins/downlink/requests › click Brightcart › click "Go to Wait" › click Ask › click "Can they charge me for this?" › until "a fee would not usually be allowed"` | Northwind Air at Wait, with the assistant open. Two suggested prompts for the step. The user asked whether a fee is allowed. The answer uses the GDPR and this request, and says it is not legal advice. |
| `dr-requests-letter-ai` | DR-20 | `downlink-model › go #/plugins/downlink/requests › click Streamly › click Hide › click Reword › type "Ask for a change" "Make it friendlier, it's a small company" › click Ask in "Runs on this computer. Nothing is sent anywhere." › until "Keep mine"` | Streamly's letter, reworded. The panel shows the warning that rewording can change what the letter asks for in law, then the user's request. The reworded letter is above the user's own, with a line that it still names both requests and the deadline. "Use this", "Keep mine", and "Use the template". |

The rights Ask is drawn only on Wait, in the due box. On Ask, the letter, Send, and Follow up it sits under the step's help, with that step's two prompts (decided 2026-11-06). The controls show on `downlink-ai-on`, which has the assistant on and no model, so the panel asks for one.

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
