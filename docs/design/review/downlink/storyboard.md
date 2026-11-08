# Downlink screens: storyboard

Written by `pnpm design:storyboard` from [the screen list](../../../plugins/downlink/design/screens.md). Do not edit it by hand. The frames are in the order a user meets them, two to a row. Open a picture for its full size, and read what it shows in the list under its grid.

Contents: [Overview](#overview) (2) · [Prepare](#prepare) (9) · [Ask and send](#ask-and-send) (5) · [Wait](#wait) (7) · [Follow up](#follow-up) (2) · [Close and remove](#close-and-remove) (3) · [With the assistant](#with-the-assistant) (3)

## Overview

<table>
<tr>
<td width="50%" valign="top"><a href="overview/dr-overview-start.png"><img src="overview/dr-overview-start.png" alt="dr-overview-start" width="100%"></a><br><b>1. dr-overview-start</b><br>DR-01, APP-09</td>
<td width="50%" valign="top"><a href="overview/dr-overview.png"><img src="overview/dr-overview.png" alt="dr-overview" width="100%"></a><br><b>2. dr-overview</b><br>DR-01</td>
</tr>
</table>

1. **dr-overview-start** (DR-01, APP-09). Nothing started. "About this plugin" names the four rights, says Downlink writes each request and keeps its dates, that the user sends each letter, and that the data stays on this computer. Prepare is the suggested next block, with "Say where you live" as the accent button. Ask says it needs a company and links to Prepare. Wait and Follow up say when they start.
2. **dr-overview** (DR-01). A running journey. The lead names the count, the law, and the country. "Late and due soon" lists Brightcart, late 6 days, and Halcyon Gym, due in 5 days, each with Open, and today's date. Prepare is done (the Netherlands, 14 companies, 11 from Uplink). Ask has 3 not sent, one needing a contact. Wait has 5, with the next due dates and one waiting on the user's ID. Follow up is the suggested next block, because Brightcart is late, with "Remind Brightcart" as the accent button, Kestrel Bank answered in part, and 4 closed with a check due 12 Jan.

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
<td width="50%" valign="top"><a href="prepare/dr-prepare-companies-list.png"><img src="prepare/dr-prepare-companies-list.png" alt="dr-prepare-companies-list" width="100%"></a><br><b>9. dr-prepare-companies-list</b><br>DR-03, DR-04</td>
<td width="50%" valign="top"><a href="prepare/dr-prepare-add.png"><img src="prepare/dr-prepare-add.png" alt="dr-prepare-add" width="100%"></a><br><b>10. dr-prepare-add</b><br>DR-04</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="prepare/dr-prepare-from-uplink.png"><img src="prepare/dr-prepare-from-uplink.png" alt="dr-prepare-from-uplink" width="100%"></a><br><b>11. dr-prepare-from-uplink</b><br>DR-05</td>
</tr>
</table>

3. **dr-prepare** (DR-02). Prepare, Where you live open. The help says the law depends on where the user lives and that whether it reaches a company outside Europe is the company's to answer. A form: country (the Netherlands), the law (GDPR), the deadline rule in words with the extension rule under it, and the regulator. "Use the Netherlands", and a line that a letter already sent keeps its law.
4. **dr-prepare-germany** (DR-02). Where you live with Germany picked. A State select follows the country, with a line that each German state has its own regulator for companies. The regulator is that state's (Bavaria). "Use Germany, Bavaria".
5. **dr-prepare-country-open** (DR-02). The Country list open. A search field at the top, "Search countries", then the countries in groups: one per law, "Covered: GDPR" and "Covered: UK GDPR", then "Other countries", each A to Z. The list scrolls under the field.
6. **dr-prepare-country-search** (DR-02). The same with "ger" typed. Only matching countries stay, under their groups: Germany under Covered: GDPR, then Algeria, Niger, and Nigeria under Other countries. A group with no match is hidden.
7. **dr-prepare-not-covered** (DR-02). The same with Canada picked. A box says Canada is not covered in this version, that its law differs and Downlink does not pretend it is the same, and that records can still be kept by hand with no due date and no complaint. "Keep records by hand" and "Pick another country".
8. **dr-prepare-companies** (DR-03, DR-05). Companies open. The help says where the list comes from, that it may be out of date, and that the company's privacy policy has the last word. A search for "stream": a company already on the list, one picked, one whose entry says the law may not reach it, and one reachable only by post. Each row has its contact and the date it was checked. "Add 1 company", "Add one that is not listed", and when services last came from Uplink.
9. **dr-prepare-companies-list** (DR-03, DR-04). Companies with the search empty. "Your list" shows each company on the list with its contact and where it came from. The one the user added says so, with Edit and Remove. Remove opens `dr-confirm-remove`.
10. **dr-prepare-add** (DR-04). Add a company. The help says where a privacy contact is usually found. Name, privacy email, web form, and postal address, with "At least one of the three". The email holds "privacy at halcyongym" with the stronger border and a "!" line giving an example. "Add Halcyon Gym" is dimmed until it is fixed.
11. **dr-prepare-from-uplink** (DR-05). After a hand-over. The help strip and the search stay at the top. A line says 11 services arrived from Uplink on 4 Nov, names and domains only, and 2 were already there. The matched ones, with the contact from the list, and "From Uplink" on each. Three with no contact, each with "Add a contact": one the user added in Uplink has no domain. A line says a letter needs a contact, and that Downlink did not read Uplink. The user's other companies follow under Your list.

## Ask and send

<table>
<tr>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-ask.png"><img src="ask-and-send/dr-requests-ask.png" alt="dr-requests-ask" width="100%"></a><br><b>12. dr-requests-ask</b><br>DR-06</td>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-letter.png"><img src="ask-and-send/dr-requests-letter.png" alt="dr-requests-letter" width="100%"></a><br><b>13. dr-requests-letter</b><br>DR-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-letter-offer.png"><img src="ask-and-send/dr-requests-letter-offer.png" alt="dr-requests-letter-offer" width="100%"></a><br><b>14. dr-requests-letter-offer</b><br>DR-07</td>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-letter-by-hand.png"><img src="ask-and-send/dr-requests-letter-by-hand.png" alt="dr-requests-letter-by-hand" width="100%"></a><br><b>15. dr-requests-letter-by-hand</b><br>DR-02, DR-07</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="ask-and-send/dr-requests-send.png"><img src="ask-and-send/dr-requests-send.png" alt="dr-requests-send" width="100%"></a><br><b>16. dr-requests-send</b><br>DR-08</td>
</tr>
</table>

12. **dr-requests-ask** (DR-06). Requests, Streamly open at Ask. The list on the left is grouped Follow up, Wait, Ask, each row with what was asked and its status. The help names the four rights and their articles, and why a copy comes first. Four choices with checkboxes, each with what it gets and what it does not. A copy is ticked and marked "Suggested first". Correction is ticked, with its text field. "Write the letter". Export sits in the toolbar for DR-16.
13. **dr-requests-letter** (DR-07). Streamly's letter. The help says the template is the wording the law asks for, asks only what the company needs, and needs no reason. Name, the address used with them, and an optional reference that says to add only what the company already has. The letter, marked "Edited by you", with "Use the template". The foot says the customer number is still blank and the user can send without it. "Next: send it".
14. **dr-requests-letter-offer** (DR-07). Streamly's letter, the first to this company. Name and address are empty, and one line above them offers the details used with Brightcart, with Use them. Nothing is filled until the user chooses it. The letter shows the blanks in brackets.
15. **dr-requests-letter-by-hand** (DR-02, DR-07). A request kept by hand, for someone in Switzerland. The pill says By hand. The help says there is no template and no deadline. An empty letter to write or paste, and a line that no due date or complaint follows.
16. **dr-requests-send** (DR-08). Hearthome Insurance at Send. The help says Downlink never sends and to keep any receipt. The company's three ways, each with its own buttons: email (Copy the letter, Open as a draft), web form (Open the form), and post (Save the letter). "Did you send it?" with the date, today by default, the due date that follows, and "Mark sent". When the company takes more than one way, a row under the date asks which, because post moves the due date (accepted 2026-11-05).

## Wait

<table>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-wait.png"><img src="wait/dr-requests-wait.png" alt="dr-requests-wait" width="100%"></a><br><b>17. dr-requests-wait</b><br>DR-09, DR-10</td>
<td width="50%" valign="top"><a href="wait/dr-requests-mark.png"><img src="wait/dr-requests-mark.png" alt="dr-requests-mark" width="100%"></a><br><b>18. dr-requests-mark</b><br>DR-10</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-dates.png"><img src="wait/dr-requests-dates.png" alt="dr-requests-dates" width="100%"></a><br><b>19. dr-requests-dates</b><br>DR-08, DR-09</td>
<td width="50%" valign="top"><a href="wait/dr-requests-answered.png"><img src="wait/dr-requests-answered.png" alt="dr-requests-answered" width="100%"></a><br><b>20. dr-requests-answered</b><br>DR-10</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-id.png"><img src="wait/dr-requests-id.png" alt="dr-requests-id" width="100%"></a><br><b>21. dr-requests-id</b><br>DR-11</td>
<td width="50%" valign="top"><a href="wait/dr-requests-id-reply.png"><img src="wait/dr-requests-id-reply.png" alt="dr-requests-id-reply" width="100%"></a><br><b>22. dr-requests-id-reply</b><br>DR-11</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="wait/dr-requests-extended.png"><img src="wait/dr-requests-extended.png" alt="dr-requests-extended" width="100%"></a><br><b>23. dr-requests-extended</b><br>DR-10</td>
</tr>
</table>

17. **dr-requests-wait** (DR-09, DR-10). Northwind Air at Wait. The help says the deadline and the extension rule. The due date, the days left, the rule in words, and "Change the dates". The progress timeline, dated, with the next step as a hollow dot. "Mark what Northwind did": acknowledged, asked for my ID, claimed more time, answered, refused. "Close the request".
18. **dr-requests-mark** (DR-10). Northwind Air at Wait, with "Claimed more time" pressed. A form under the buttons: the day, the new due date they gave with a note that the law allows until 18 Jan 2027, and their reason or a note. Save and Cancel. Every kind of mark uses this layout with its own field.
19. **dr-requests-dates** (DR-08, DR-09). Northwind Air with "Change the dates" open: sent on, and they got it on, with a note that post counts from the day it arrived. The due date that follows. Save and Cancel.
20. **dr-requests-answered** (DR-10). Kestrel Bank, answered in part. The help says what a full answer contains and that Downlink keeps only the ticks and the note. The six things, three ticked. A box says three are missing, that a reminder can name them and a complaint is possible, with "Write a reminder". "Close as done".
21. **dr-requests-id** (DR-11). Lumen Ferry, waiting on the user's ID. The help says when a company may ask, that the deadline pauses, and what is usually enough. The history quotes the request for a passport. A line says the deadline is paused. "I sent proof" with a date and the new due date, and "This asks for too much" with "Write that reply". A line says Downlink never asks for, keeps, or attaches an ID document.
22. **dr-requests-id-reply** (DR-11). Lumen Ferry after "This asks for too much". "I sent proof" folds to one button, and the reply opens in full: a short letter saying a reply from the account's address should be enough, Copy the reply, Open as a draft, and Mark reply sent, which adds it to the progress.
23. **dr-requests-extended** (DR-10). Parcelwise, extended. The company claimed until 15 Feb. The due date shows 5 Jan, the most the law allows, and says their date is kept in the history. A box says a busy period is not usually a reason the law accepts, with "Write a reminder".

## Follow up

<table>
<tr>
<td width="50%" valign="top"><a href="follow-up/dr-requests-reminder.png"><img src="follow-up/dr-requests-reminder.png" alt="dr-requests-reminder" width="100%"></a><br><b>24. dr-requests-reminder</b><br>DR-12</td>
<td width="50%" valign="top"><a href="follow-up/dr-requests-complaint.png"><img src="follow-up/dr-requests-complaint.png" alt="dr-requests-complaint" width="100%"></a><br><b>25. dr-requests-complaint</b><br>DR-13</td>
</tr>
</table>

24. **dr-requests-reminder** (DR-12). Brightcart, late 6 days, at Follow up. The help says a reminder is not required, does not move the deadline, and a complaint follows in about two weeks. The history marks it late. The reminder letter with the dates filled in, Copy, Open as a draft, "Mark reminder sent", and "Complain now instead".
25. **dr-requests-complaint** (DR-13). Brightcart, complaint. The help says what the regulator can and cannot do, that it is free, and may take months. The complaint to the Autoriteit Persoonsgegevens with each date. What the regulator usually wants attached: the request, which Downlink kept, no reminder (not required), and no reply. Copy, "Open the complaint page", and "Mark complaint sent".

## Close and remove

<table>
<tr>
<td width="50%" valign="top"><a href="close-and-remove/dr-close.png"><img src="close-and-remove/dr-close.png" alt="dr-close" width="100%"></a><br><b>26. dr-close</b><br>DR-14, DR-15</td>
<td width="50%" valign="top"><a href="close-and-remove/dr-requests-closed.png"><img src="close-and-remove/dr-requests-closed.png" alt="dr-requests-closed" width="100%"></a><br><b>27. dr-requests-closed</b><br>DR-14, DR-15, DR-17</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="close-and-remove/dr-confirm-remove.png"><img src="close-and-remove/dr-confirm-remove.png" alt="dr-confirm-remove" width="100%"></a><br><b>28. dr-confirm-remove</b><br>DR-17</td>
</tr>
</table>

26. **dr-close** (DR-14, DR-15). Dialog over Requests. Close the request to Halcyon Gym: done or given up, a note, and, because it was a deletion, "Check again later" with In 6 months (4 May 2027), Pick a date, or No check.
27. **dr-requests-closed** (DR-14, DR-15, DR-17). The list filtered to Closed: done, done with a check, and given up. Orbit Mobile open, closed as done after a deletion. Its history quotes what they kept by law. "Check again on 12 Jan 2027" with Change and Drop it, a line that the overview lists it from that day and the app does not notify while closed, and "Ask for a copy now". Reopen, and Remove in the danger color.
28. **dr-confirm-remove** (DR-17). Dialog. Remove Orbit Mobile: what is deleted from Freeorbit, that backups made before today still hold it, that a sent letter is not unsent and the company is not contacted. Export first, Keep it, and Remove. The same dialog opens from Remove on every request panel and on Your list in Companies.

## With the assistant

<table>
<tr>
<td width="50%" valign="top"><a href="with-the-assistant/dr-requests-reply-ai.png"><img src="with-the-assistant/dr-requests-reply-ai.png" alt="dr-requests-reply-ai" width="100%"></a><br><b>29. dr-requests-reply-ai</b><br>DR-18</td>
<td width="50%" valign="top"><a href="with-the-assistant/dr-requests-rights-ai.png"><img src="with-the-assistant/dr-requests-rights-ai.png" alt="dr-requests-rights-ai" width="100%"></a><br><b>30. dr-requests-rights-ai</b><br>DR-19</td>
</tr>
<tr>
<td width="50%" valign="top"><a href="with-the-assistant/dr-requests-letter-ai.png"><img src="with-the-assistant/dr-requests-letter-ai.png" alt="dr-requests-letter-ai" width="100%"></a><br><b>31. dr-requests-letter-ai</b><br>DR-20</td>
</tr>
</table>

29. **dr-requests-reply-ai** (DR-18). Kestrel Bank, answered in part, with the assistant open. The list narrows and puts each status under its name. "Is it complete?" sits beside What came. The user pasted the reply. The answer names what seems answered and what seems missing, and says it is a reading, the ticks are not changed, and the text is not kept.
30. **dr-requests-rights-ai** (DR-19). Northwind Air at Wait, with the assistant open. Two suggested prompts for the step. The user asked whether a fee is allowed. The answer uses the GDPR and this request, and says it is not legal advice.
31. **dr-requests-letter-ai** (DR-20). Streamly's letter, reworded. The panel shows the warning that rewording can change what the letter asks for in law, then the user's request. The reworded letter is above the user's own, with a line that it still names both requests and the deadline. "Use this", "Keep mine", and "Use the template".
