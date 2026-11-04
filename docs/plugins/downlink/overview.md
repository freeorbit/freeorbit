# Downlink

Ask companies what they hold about you. The second plugin, and the first that goes past Google. The user asks companies for a copy of their data, for its deletion, for an end to marketing, or for a correction. The plugin writes each request and keeps every deadline. It is a built-in plugin: its screens and its logic ship with the app.

Downlink is the signal a craft sends back down. Here it is the user's data coming back to them, and it pairs with Uplink. Story prefix: `DR-`, for data requests. Stories are in [user-stories.md](user-stories.md). Flows are in [user-flows.md](user-flows.md). The research behind it is in [data-requests.md](../../research/data-requests.md).

## Purpose

The user can ask any number of companies what they hold, and see each request through to an answer, without a spreadsheet of dates. Free generators already write the letter. What people lose is the rest: the date it went, the date it is due, a pause for an ID check, a reply that leaves things out, a reminder, and a complaint. The plugin remembers all of that. The user does the part only they can do: sending each request and reading each reply.

## Who it is for

The everyday user described in [personas](../../app/personas.md). They do not know the law's article numbers and do not need to. The power user gets the same journey, with the letter text, the dates, and an export in reach. The first pass has no Advanced options. The journey is completable with the AI assistant off and with no model downloaded.

## Phases

```mermaid
flowchart LR
  where[Where you live] --> pick[Pick companies]
  pick --> ask[Choose what to ask]
  ask --> letter[Read the letter]
  letter --> send[Send it yourself]
  send --> wait[Wait for the answer]
  wait --> reply[Record the reply]
  reply --> follow[Remind or complain]
  follow --> close[Close the request]
  close --> later[Check again later]
```

The phases run per company, not once for the whole journey. One company can be waiting while another is still being picked. The user can pause anywhere, and add a company at any time.

| Phase | What the user gets |
| --- | --- |
| Where you live | A plain choice of where they live, which decides the law, the deadlines, and the regulator. The first pass covers the EU, the EEA, and the UK. Anywhere else is told so, plainly. |
| Pick companies | A shipped list of companies with their privacy contact, a company they type in, and services handed over from Uplink when they approve it. |
| Choose what to ask | Access, erasure, an end to marketing, or a correction, each in a line of plain words, and what each can and cannot do. |
| Read the letter | The letter for that law and that request, filled in, which they can edit. |
| Send it yourself | The letter copied, opened as a draft in their mail app, or the company's web form opened. They mark it sent, with the date. |
| Wait | The date each answer is due, by the law's rule, and the requests that are late. |
| Record the reply | What came back, with the date and a note. A company asking for ID, or claiming more time, moves the due date the way the law allows. |
| Remind or complain | A reminder letter when a company is late or answers in part, then a complaint to the regulator with the dates filled in. The user sends both. |
| Close | A request marked done or given up. Its record stays until they delete it. |
| Check again later | An optional reminder, months after an erasure, to ask whether the data is really gone. |

The plugin's overview is where every request is seen at once, and groups the phases into four blocks:

| Block | Phases inside it |
| --- | --- |
| Prepare | Where you live, pick companies |
| Ask | Choose what to ask, read the letter, send it yourself |
| Wait | Wait, record the reply |
| Follow up | Remind or complain, close, check again later |

The overview shows how many requests sit in each state, what is due in the next seven days, what is late, and the one next step the plugin suggests. The rest stays visible.

## Data it keeps

All of it stays on the machine, and the user can delete it (APP-08).

- Where the user lives.
- The details the user puts in a letter: their name, the address or account they use with each company, and any reference the company gave them.
- Per request: the company, what was asked, the letter as sent, each date, each status, and the user's notes.

It does not keep the files a company sends, an ID document, or the text of a reply. The user keeps those wherever they choose.

## In scope

- GDPR and UK GDPR, for a user who lives in the EU, the EEA, or the UK.
- Access, erasure, objection to direct marketing, and correction.
- Many companies in one journey, each with its own requests.
- A shipped company list, a company the user adds, and a hand-over from Uplink.
- Deadlines, an ID check, an extension, a reminder, a complaint, and a check months later.
- An export of the record of requests.

## Out of scope for this plugin

- Sending a request for the user, by mail or a web form, or logging into a company's site.
- Other countries' laws in the first pass. They are researched in [data-requests.md](../../research/data-requests.md#other-countries-for-later-passes). Each is another law row later, in the same journey.
- Deciding whether a law applies to a company. The plugin explains it. The company answers it.
- Legal advice. The letters and the help say what the law says. They do not advise on a case.
- Reading, storing, or summarizing the data a company sends back.
- Data brokers found by searching for the user. That is a later plugin.
- Telling the user when a deadline passes while the app is closed. See the open question in [build-order.md](../../log/open-questions.md#not-tied-to-a-chunk-yet).

## AI

Optional, and off unless the user has turned it on in app settings. With AI on, the plugin can say whether a reply the user pastes answers the request in full, answer questions about the user's rights and the step on screen, and reword a letter. Each has a written path with AI off: the list of what a full answer contains, the step help, and the editable template. A reworded letter comes with a warning that rewording can change what it asks for in law, and the template stays one click away.

## Backlog, not this pass

- Other countries' laws, one row at a time.
- A deadline the user's own calendar can hold, such as a calendar file per due date.
- The same request to many companies in one go.
- A shared list of how fast each company answered.
