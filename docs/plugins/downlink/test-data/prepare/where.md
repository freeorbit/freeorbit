# Downlink test data: where you live

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| Each of the 31 covered countries names its law (GDPR, or UK GDPR for GB) and its regulator, as the shipped row gives. IS, LI, and NO name GDPR | DR-02 | R-25, R-27, R-49 |
| Picking DE asks for a state. Each of the 16 states names its own regulator row | DR-02 | R-25, R-27 |
| CH and US say plainly that this version covers only the EU, the EEA, and the UK. No other law is named | DR-02 | R-23 |
| At `downlink-lives-ch` a request can be kept by hand, with no due date worked out | DR-02 | R-55 |
| At `downlink-one-sent-gb`, a change to DE-BY leaves the Bright Kettle request on UK GDPR, the ICO, and due 2026-05-20, and it says so | DR-02 | R-34, R-64 |
| The same change leaves the letter as sent the same, byte for byte | DR-02 | R-34 |
| At `downlink-de-by-sent`, a change to `DE-BE` leaves the Bücherwurm request's law and due date unchanged. A complaint goes to the `DE-BE` regulator row | DR-02, DR-13 | R-64 |
| A change to CH leaves each sent request as it was. The redrafting of Not sent letters is checked under Ask (DR-07), in part 2 | DR-02, DR-07 | R-64 |
| The help says the law depends on where I live, and that whether it reaches a company outside Europe is for the company to answer | DR-02 | |
| With AI off and no model, the step finishes and the assistant stub records zero calls | DR-02 | R-29 |

## Edge-case fixtures

| Fixture | Varies | Expect | Stories | Rules | Reach |
| --- | --- | --- | --- | --- | --- |
| pr-15 | A move from GB to `DE-BY`, to NO, and to CH | After each move:<br>• sent Bright Kettle keeps UK GDPR, the ICO, and 2026-05-20, and says so<br>• its letter as sent is the same, byte for byte<br>• Larkspur's letter is redrafted under the new law<br>• Hollin's keeps my text and canary, with a note to check it<br>• in CH, unedited unsent letters become kept by hand, with no due date | DR-02 | R-34, R-64, R-88 | stored in `downlink-where-mixed-letters`, change where I live |
| pr-16 | GB to `DE-BY`, then back to GB | After both moves:<br>• Bright Kettle never changes<br>• Larkspur is redrafted each time<br>• Hollin keeps my text both times<br>• "Use the template" then gives the GB template | DR-02, DR-07 | R-64, R-88 | stored in `downlink-where-mixed-letters`, change where I live |
| pr-17 | DE picked with no state, then quit; and Save pressed twice | Where I live stays GB, never DE without a state. One change, none applied twice | DR-02 | R-86 | typed at `downlink-where-mixed-letters`, Save |
| pr-18 | After a move to `DE-BY`, Bright Kettle's sent date corrected to 2026-04-18, at 23:30 and at 00:30 local | It stays under UK GDPR and the ICO. The due date follows the UK row from 2026-04-18, and the kept letter is unchanged | DR-02, DR-08 | R-34, R-60 | date at `downlink-where-mixed-letters`, correct sent date |
| pr-19 | Medium profile, every unsent letter a mix of edited and unedited, then a move to NO | Every sent request matches its manifest row from before the move. Unedited letters are redrafted; edited ones keep their text and get the note | DR-02 | R-24, R-64, R-88 | stored in `downlink-medium-mix`, change where I live |
