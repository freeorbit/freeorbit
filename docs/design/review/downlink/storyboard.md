# Downlink screens: storyboard

Written by `wf design storyboard` from [the screen list](../../../plugins/downlink/design/screens.md). Do not edit it by hand. The frames are in the order a user meets them, two to a row. Open a picture for its full size, and read what it shows in the list under its grid.

Contents: [Overview](#overview) (2) · [Prepare](#prepare) (12) · [Ask and send](#ask-and-send) (7) · [Wait](#wait) (7) · [Follow up](#follow-up) (3) · [Close and remove](#close-and-remove) (3) · [With the assistant](#with-the-assistant) (3)

## Overview

<table>
<tr>
<td width="50%" valign="top"><a href="overview/dr-overview-start.png"><img src="overview/dr-overview-start.png" alt="dr-overview-start" width="100%"></a><br><b>1. dr-overview-start</b><br>DR-01, APP-09</td>
<td width="50%" valign="top"><a href="overview/dr-overview.png"><img src="overview/dr-overview.png" alt="dr-overview" width="100%"></a><br><b>2. dr-overview</b><br>DR-01</td>
</tr>
</table>

1. **dr-overview-start** (DR-01, APP-09). Nothing started.
   - "About this plugin": the four rights, letters written and dates kept
   - The user sends each letter, and data stays on this computer
   - Prepare is suggested next, with "Say where you live"
   - Ask needs a company and links to Prepare
   - Wait and Follow up say when they start
2. **dr-overview** (DR-01). A running journey; the lead names the count, the law, and the country.
   - "Late and due soon": Larkspur Rail late 1 day
   - Quillon Bank due today, Fjordlys due 21 May
   - Prepare done: the United Kingdom, 9 companies, none from Uplink
   - Ask: Moss & Pike, 1 not sent
   - Wait: Fjordlys, Bücherstube, and Ostrava Lamps waiting on ID
   - Follow up suggested, with "Remind Larkspur Rail"
   - Bright Kettle answered in full, Tamarind Outfitters refused; 1 closed (Netflix), no check

## Prepare

<table>
<tr>
<td width="50%" valign="top"><a href="prepare/dr-prepare.png"><img src="prepare/dr-prepare.png" alt="dr-prepare" width="100%"></a><br><b>3. dr-prepare</b><br>DR-02</td>
<td width="50%" valign="top"><a href="prepare/dr-prepare-germany.png"><img src="prepare/dr-prepare-germany.png" alt="dr-prepare-germany" width="100%"></a><br><b>4. dr-prepare-germany</b><br>DR-02</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/dr-prepare-country-open.png"><img src="prepare/dr-prepare-country-open.png" alt="dr-prepare-country-open" width="100%"></a><br><b>5. dr-prepare-country-open</b><br>DR-02</td>
<td width="50%" valign="top"><a href="prepare/dr-prepare-country-search.png"><img src="prepare/dr-prepare-country-search.png" alt="dr-prepare-country-search" width="100%"></a><br><b>6. dr-prepare-country-search</b><br>DR-02</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/dr-prepare-not-covered.png"><img src="prepare/dr-prepare-not-covered.png" alt="dr-prepare-not-covered" width="100%"></a><br><b>7. dr-prepare-not-covered</b><br>DR-02</td>
<td width="50%" valign="top"><a href="prepare/dr-prepare-companies.png"><img src="prepare/dr-prepare-companies.png" alt="dr-prepare-companies" width="100%"></a><br><b>8. dr-prepare-companies</b><br>DR-03, DR-05</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/dr-prepare-companies-no-match.png"><img src="prepare/dr-prepare-companies-no-match.png" alt="dr-prepare-companies-no-match" width="100%"></a><br><b>9. dr-prepare-companies-no-match</b><br>DR-03, DR-04</td>
<td width="50%" valign="top"><a href="prepare/dr-prepare-companies-needs-residence.png"><img src="prepare/dr-prepare-companies-needs-residence.png" alt="dr-prepare-companies-needs-residence" width="100%"></a><br><b>10. dr-prepare-companies-needs-residence</b><br>DR-02, DR-03</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/dr-prepare-companies-list.png"><img src="prepare/dr-prepare-companies-list.png" alt="dr-prepare-companies-list" width="100%"></a><br><b>11. dr-prepare-companies-list</b><br>DR-03, DR-04</td>
<td width="50%" valign="top"><a href="prepare/dr-prepare-companies-none.png"><img src="prepare/dr-prepare-companies-none.png" alt="dr-prepare-companies-none" width="100%"></a><br><b>12. dr-prepare-companies-none</b><br>DR-03</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/dr-prepare-add.png"><img src="prepare/dr-prepare-add.png" alt="dr-prepare-add" width="100%"></a><br><b>13. dr-prepare-add</b><br>DR-04</td>
<td width="50%" valign="top"><a href="prepare/dr-prepare-from-uplink.png"><img src="prepare/dr-prepare-from-uplink.png" alt="dr-prepare-from-uplink" width="100%"></a><br><b>14. dr-prepare-from-uplink</b><br>DR-05</td>
</tr>
</table>

3. **dr-prepare** (DR-02). Prepare, with Where you live open.
   - Help: the law depends on where the user lives
   - Whether it reaches a company outside Europe is the company's to answer
   - Form: country, the law (UK GDPR), and the deadline and extension rules
   - The regulator, the ICO
   - "Use the United Kingdom"; a letter already sent keeps its law
4. **dr-prepare-germany** (DR-02). Where you live with Germany picked, for Małgorzata Kühn-Wiśniewska.
   - A State select follows the country
   - Each state in Germany has its own regulator for companies
   - The regulator is Bavaria's, and "Use Germany, Bavaria"
5. **dr-prepare-country-open** (DR-02). The Country list open, the field reading United Kingdom.
   - "Search countries" at the top
   - Groups: "Covered: GDPR", "Covered: UK GDPR", then "Other countries"
   - Each A to Z, scrolling under the field
6. **dr-prepare-country-search** (DR-02). The same with "ger" typed; the regulator block reads the ICO.
   - Germany under Covered: GDPR
   - Algeria, Niger, and Nigeria under Other countries
   - A group with no match is hidden
7. **dr-prepare-not-covered** (DR-02). The same with Switzerland picked, for Lukas Brändli.
   - Switzerland is not covered in this version, and its law differs
   - Records can still be kept by hand, with no due date or complaint
   - "Keep records by hand" and "Pick another country"
8. **dr-prepare-companies** (DR-03, DR-05). Companies open, with a search for "bright".
   - Help: where the list comes from, that it may be out of date
   - The company's privacy policy has the last word
   - Rows: one listed, one picked, one the law may not reach, one post-only
   - Each row has its contact and checked date
   - "Add 1 company" and "Add one that is not listed"
   - 4 on your list, all added by you
   - Known drift until 38h (D-DR-049): the test list is not loaded
   - The search runs over the shipped list; no term gives each kind of row
9. **dr-prepare-companies-no-match** (DR-03, DR-04). Companies searched for a name the list lacks.
   - An empty Placeholder: it can be added by hand (39c)
10. **dr-prepare-companies-needs-residence** (DR-02, DR-03). Companies before where you live is set.
   - An empty Placeholder: say where first, and why (39c)
11. **dr-prepare-companies-list** (DR-03, DR-04). Companies with the search empty.
   - "Your list": 11 companies
   - 7 from Uplink on 14 May 2026, and 4 added by you
   - Bright Kettle, Larkspur Rail (form only), Hollin & Daughters (post only), Moss & Pike
   - Each of those four has Edit and Remove
   - Netflix from Uplink, with the shipped list's contact
   - Remove opens `dr-confirm-remove`
   - Known drift until 38h (D-DR-049): the test list is not loaded
   - So no row is "from the list, checked …"
12. **dr-prepare-companies-none** (DR-03). Companies with none on the list and the search empty.
   - An empty Placeholder between the search and Add one that is not listed (39c)
13. **dr-prepare-add** (DR-04). Add a company.
   - Help: where a privacy contact is usually found
   - Name, privacy email, web form, and postal address; at least one of three
   - The email "privacy at pikeforms" has the stronger border and an example line, privacy@pikeforms.test
   - "Add Pike Forms Ltd" is dimmed until fixed
14. **dr-prepare-from-uplink** (DR-05). After a hand-over; the help and search stay at the top.
   - 8 services arrived from Uplink on 14 May 2026; 1 was already there
   - Netflix matched, with the list's contact and "From Uplink"
   - Six have no contact, Fennimore Games among them, each with "Add a contact"
   - A letter needs a contact, and Downlink did not read Uplink
   - Your list follows: Bright Kettle, Larkspur Rail, Hollin & Daughters, Moss & Pike
   - Known drift until 38h (D-DR-049): the test list is not loaded
   - So matches come from the shipped list; P1 has no service without a domain

## Ask and send

<table>
<tr>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-ask.png"><img src="ask-and-send/dr-requests-ask.png" alt="dr-requests-ask" width="100%"></a><br><b>15. dr-requests-ask</b><br>DR-06</td>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-none.png"><img src="ask-and-send/dr-requests-none.png" alt="dr-requests-none" width="100%"></a><br><b>16. dr-requests-none</b><br>DR-06</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-letter.png"><img src="ask-and-send/dr-requests-letter.png" alt="dr-requests-letter" width="100%"></a><br><b>17. dr-requests-letter</b><br>DR-07</td>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-letter-offer.png"><img src="ask-and-send/dr-requests-letter-offer.png" alt="dr-requests-letter-offer" width="100%"></a><br><b>18. dr-requests-letter-offer</b><br>DR-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-letter-by-hand.png"><img src="ask-and-send/dr-requests-letter-by-hand.png" alt="dr-requests-letter-by-hand" width="100%"></a><br><b>19. dr-requests-letter-by-hand</b><br>DR-02, DR-07</td>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-letter-moved.png"><img src="ask-and-send/dr-requests-letter-moved.png" alt="dr-requests-letter-moved" width="100%"></a><br><b>20. dr-requests-letter-moved</b><br>DR-02, DR-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-send.png"><img src="ask-and-send/dr-requests-send.png" alt="dr-requests-send" width="100%"></a><br><b>21. dr-requests-send</b><br>DR-08</td>
</tr>
</table>

15. **dr-requests-ask** (DR-06). Requests, Bright Kettle open at Ask.
   - The list: Bright Kettle, Larkspur Rail, Hollin & Daughters, Moss & Pike
   - Each is Not sent
   - Help: the four rights, their articles, and why a copy comes first
   - Four checkboxes, each with what it gets and does not
   - A copy ticked and "Suggested first"; Correction ticked, with its field
   - "Write the letter", and Export in the toolbar (DR-16)
16. **dr-requests-none** (DR-06). Requests with no companies.
   - An empty Placeholder in the list, and Add a company under it (39c)
17. **dr-requests-letter** (DR-07). Bright Kettle's letter, for a copy and a correction.
   - Help: the template is the law's wording, asks little, and needs no reason
   - Rhea Marlow, rhea.marlow@example.com, and an optional reference
   - The letter, "Edited by you", with "Use the template"
   - It asks for an answer by 15 June 2026
   - "Next: send it"
18. **dr-requests-letter-offer** (DR-07). Larkspur Rail's letter, the first to this company.
   - Name and address are empty
   - One line offers the details used with Bright Kettle, with Use them
   - Rhea Marlow, rhea.marlow+shop@example.com, TEST-RM-0417
   - Nothing is filled until chosen; the letter shows blanks in brackets
19. **dr-requests-letter-by-hand** (DR-02, DR-07). A request to Moss & Pike kept by hand, with a By hand pill.
   - For Lukas Brändli, who lives in Switzerland
   - Help: a plain letter that names no law, and no deadline
   - The details form, blank, and the plain letter with its blanks named
   - No due date or complaint follows
20. **dr-requests-letter-moved** (DR-02, DR-07). Larkspur Rail's letter after Rhea moved from the UK to Bavaria.
   - The pill reads GDPR
   - A note above the letter names the move and its old law
   - Her own words stay, with Use the template
21. **dr-requests-send** (DR-08). Quillon Bank at Send.
   - Help: Downlink never sends, so keep any receipt
   - Email, privacy@quillon.test: Copy the letter, Open as a draft
   - Web form, quillon.test/privacy/request: Open the form
   - Post: Save the letter
   - To Quillon Bank, Data Protection, 1 Test Square, Leeds ZZ99 1QB
   - "Did you send it?": 14 May, due 15 Jun 2026, "Mark sent"
   - How it went: By email, Web form, or By post; and Back
   - With several ways, a row asks which, since post moves the due date

## Wait

<table>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-wait.png"><img src="wait/dr-requests-wait.png" alt="dr-requests-wait" width="100%"></a><br><b>22. dr-requests-wait</b><br>DR-09, DR-10</td>
<td width="50%" valign="top"><a href="wait/dr-requests-mark.png"><img src="wait/dr-requests-mark.png" alt="dr-requests-mark" width="100%"></a><br><b>23. dr-requests-mark</b><br>DR-10</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-dates.png"><img src="wait/dr-requests-dates.png" alt="dr-requests-dates" width="100%"></a><br><b>24. dr-requests-dates</b><br>DR-08, DR-09</td>
<td width="50%" valign="top"><a href="wait/dr-requests-answered.png"><img src="wait/dr-requests-answered.png" alt="dr-requests-answered" width="100%"></a><br><b>25. dr-requests-answered</b><br>DR-10</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-id.png"><img src="wait/dr-requests-id.png" alt="dr-requests-id" width="100%"></a><br><b>26. dr-requests-id</b><br>DR-11</td>
<td width="50%" valign="top"><a href="wait/dr-requests-id-reply.png"><img src="wait/dr-requests-id-reply.png" alt="dr-requests-id-reply" width="100%"></a><br><b>27. dr-requests-id-reply</b><br>DR-11</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-extended.png"><img src="wait/dr-requests-extended.png" alt="dr-requests-extended" width="100%"></a><br><b>28. dr-requests-extended</b><br>DR-10</td>
</tr>
</table>

22. **dr-requests-wait** (DR-09, DR-10). Larkspur Rail at Wait, for a copy and deletion sent by form on 28 Apr.
   - Help: the deadline and the extension rule
   - Due 28 May, 14 days left, the rule in words, and "Change the dates"
   - The dated progress timeline: acknowledged 30 Apr, TEST-REF-LR-01; the next step a hollow dot
   - "Mark what Larkspur Rail did": the four marks not yet recorded
   - "Close the request"
23. **dr-requests-mark** (DR-10). Larkspur Rail at Wait, with "Claimed more time" pressed.
   - A form: the day, and the new due date they gave
   - A note that the law allows until 28 Jul 2026
   - Their reason or a note; Save and Cancel
   - Every kind of mark uses this layout with its own field
24. **dr-requests-dates** (DR-08, DR-09). Larkspur Rail with "Change the dates" open.
   - Sent on 28 Apr through their web form, and they got it that day
   - Post counts from the day it arrived
   - The due date that follows, 28 May; Save and Cancel
25. **dr-requests-answered** (DR-10). Quillon Bank, answered in part on 28 Apr, late 14 days (due 30 Apr).
   - Help: what a full answer holds; Downlink keeps only ticks and a note
   - The six things, two ticked: a copy and why they use it
   - Four missing: a reminder can name them, or a complaint
   - "Write a reminder" and "Close as done"
26. **dr-requests-id** (DR-11). Bright Kettle, waiting on the user's ID since 27 Apr.
   - Help: when a company may ask, the paused deadline, what is enough
   - The history quotes the request for a passport scan
   - "I sent proof" with a date, 14 May
   - The new due date that follows, 15 Jun
   - "This asks for too much" with "Write that reply"
   - Downlink never asks for, keeps, or attaches an ID document
27. **dr-requests-id-reply** (DR-11). Bright Kettle after "This asks for too much".
   - "I sent proof" folds to one button
   - The reply: a reply from the account's address should be enough
   - It names "my request of 20 April 2026", signed Rhea Marlow
   - Copy the reply, Open as a draft, and Mark reply sent
28. **dr-requests-extended** (DR-10). Larkspur Rail, extended; on 12 May the company claimed until 28 Aug.
   - The due date shows 28 Jul, the most the law allows
   - Their date is kept in the history
   - A busy period is not usually a reason, with "Write a reminder"

## Follow up

<table>
<tr>
<td width="50%" valign="top"><a href="follow-up/dr-requests-reminder.png"><img src="follow-up/dr-requests-reminder.png" alt="dr-requests-reminder" width="100%"></a><br><b>29. dr-requests-reminder</b><br>DR-12</td>
<td width="50%" valign="top"><a href="follow-up/dr-requests-complaint.png"><img src="follow-up/dr-requests-complaint.png" alt="dr-requests-complaint" width="100%"></a><br><b>30. dr-requests-complaint</b><br>DR-13</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="follow-up/dr-requests-complaint-language.png"><img src="follow-up/dr-requests-complaint-language.png" alt="dr-requests-complaint-language" width="100%"></a><br><b>31. dr-requests-complaint-language</b><br>DR-13</td>
</tr>
</table>

29. **dr-requests-reminder** (DR-12). Bright Kettle, sent 10 Mar, due 10 Apr, late 34 days, at Follow up.
   - Help: a reminder is optional and does not move the deadline
   - A complaint follows in about two weeks
   - The history marks it late
   - The reminder to privacy@brightkettle.test with dates filled in, Copy, Open as a draft
   - "Mark reminder sent" and "Complain now instead"
30. **dr-requests-complaint** (DR-13). Bright Kettle, complaint.
   - Help: what the regulator can do, that it is free and slow
   - The complaint to the ICO, with each date
   - Sent 10 Mar, due 10 Apr, nothing by 14 May
   - What to attach: the request, kept by Downlink; no reminder or reply
   - Copy, "Open the complaint page", and "Mark complaint sent"
31. **dr-requests-complaint-language** (DR-13). Bright Kettle, complaint, for `p-eu` living in Poland under the GDPR.
   - The complaint to UODO, signed by Małgorzata Kühn-Wiśniewska
   - Under its heading: "This regulator takes complaints in Polish." (D-DR-080)
   - The rest as `dr-requests-complaint`

## Close and remove

<table>
<tr>
<td width="50%" valign="top"><a href="close-and-remove/dr-close.png"><img src="close-and-remove/dr-close.png" alt="dr-close" width="100%"></a><br><b>32. dr-close</b><br>DR-14, DR-15</td>
<td width="50%" valign="top"><a href="close-and-remove/dr-requests-closed.png"><img src="close-and-remove/dr-requests-closed.png" alt="dr-requests-closed" width="100%"></a><br><b>33. dr-requests-closed</b><br>DR-14, DR-15, DR-17</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="close-and-remove/dr-confirm-remove.png"><img src="close-and-remove/dr-confirm-remove.png" alt="dr-confirm-remove" width="100%"></a><br><b>34. dr-confirm-remove</b><br>DR-17</td>
</tr>
</table>

32. **dr-close** (DR-14, DR-15). Dialog over Requests: close the request to Fjordlys.
   - An erasure, answered in full on 12 May
   - Done or given up, and a note
   - For a deletion, "Check again later"
   - 6 months (14 Nov 2026), Pick a date, or No check
33. **dr-requests-closed** (DR-14, DR-15, DR-17). The list filtered to Closed, three requests.
   - Netflix done, its check due today
   - Tamarind Outfitters done, with a check ahead
   - Ostrava Lamps given up
   - Tamarind Outfitters, closed as done on 3 Feb after a copy and a deletion
   - The history quotes their full answer of 1 Feb: copy, purposes, and deletion confirmed
   - "Check again on 3 Aug 2026" with Change and Drop it
   - The overview lists it from that day, with no notification
   - "Ask for a copy now", Reopen, and Remove in danger red
34. **dr-confirm-remove** (DR-17). Dialog: remove Netflix, with its one request and the check on 14 May.
   - What is deleted from Freeorbit; older backups still hold it
   - A sent letter is not unsent, and the company is not contacted
   - Export first, Keep it, and Remove
   - It opens from every request panel and from Your list

## With the assistant

<table>
<tr>
<td width="50%" valign="top"><a href="with-the-assistant/dr-requests-reply-ai.png"><img src="with-the-assistant/dr-requests-reply-ai.png" alt="dr-requests-reply-ai" width="100%"></a><br><b>35. dr-requests-reply-ai</b><br>DR-18</td>
<td width="50%" valign="top"><a href="with-the-assistant/dr-requests-rights-ai.png"><img src="with-the-assistant/dr-requests-rights-ai.png" alt="dr-requests-rights-ai" width="100%"></a><br><b>36. dr-requests-rights-ai</b><br>DR-19</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="with-the-assistant/dr-requests-letter-ai.png"><img src="with-the-assistant/dr-requests-letter-ai.png" alt="dr-requests-letter-ai" width="100%"></a><br><b>37. dr-requests-letter-ai</b><br>DR-20</td>
</tr>
</table>

35. **dr-requests-reply-ai** (DR-18). Quillon Bank, answered in part, with the assistant open.
   - The list narrows, each status under its name
   - "Is it complete?" beside What came; the user pasted the reply
   - The answer names what seems answered and what seems missing
   - It is a reading: ticks unchanged, text not kept
36. **dr-requests-rights-ai** (DR-19). Larkspur Rail at Wait, due 28 May, with the assistant open.
   - Two suggested prompts for the step, at the assistant's foot
   - The user asked whether a fee is allowed
   - The answer uses the UK GDPR and this request, and is not legal advice
37. **dr-requests-letter-ai** (DR-20). Bright Kettle's letter, for a copy and a correction, reworded.
   - The panel warns rewording can change what the letter asks in law
   - The name, address, and reference fields above the letters
   - The reworded letter sits above the user's own
   - A line says it still names both requests and the deadline, 15 June 2026
   - "Use this", "Keep mine", and "Use the template"
