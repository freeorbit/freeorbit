# Next plugin research

Candidate concepts for the second plugin, researched 2026-11-03 against [the vision](../app/vision.md). Nothing here is decided. Tool behavior is a snapshot from that day.

## What makes a good second plugin

- **It passes the vision test.** The user ends with more control of their digital life, data, or information.
- **It is a long, pausable journey.** That is what the app shell is for: progress, a checklist, resume after days.
- **It works as a guide, with AI off.**
- **It teaches us something new about the plugin shape.** A second plugin that only repeats the first one proves less about the shell than one that uses it differently.
- **It widens the brand past Google**, or at least does not narrow it further.

## Candidates

### 1. Photos move (Google Photos to another home)

Move a Google Photos library to Immich, Ente, another service, or a plain folder, keeping dates, places, and albums.

- **The pain is real and known.** Takeout puts each photo's date and place in a separate JSON file, and the pairing breaks for edited copies and long file names. Without fixing that, photos land with the wrong date.
- **Existing tools cover pieces.** immich-go imports a Takeout into Immich with its metadata. exiftool and small scripts copy dates into the files. TakePair audits the pairings. None guides a non-technical person through the whole move to a destination of their choice. That is the same gap the Gmail plugin fills.
- **It reuses** the Takeout archive work and the "choose a destination" phase.
- **Against:** large files, so disk space and long jobs matter. It keeps the brand about Google for a second plugin.

### 2. Data requests (ask companies what they hold)

Under GDPR in Europe and laws like the CCPA in California, a person can ask a company for a copy of their data, and for it to be deleted. The plugin helps the user pick the companies, writes the request letters, tracks each legal deadline (usually a month, often extendable), and keeps the replies.

- **It fits the shell closely.** A journey over weeks, with a status per company and reminders when a deadline passes.
- **It is a guide by nature.** The user sends each request themself. Nothing needs logging into a site.
- **It can build on the Gmail plugin's list of services**, which is the first test of plugins sharing something through the app.
- **It goes past Google**, which tests the brand and the vision directly.
- **Against:** the law differs by country, so the letter templates and deadlines need care. Templates need a careful legal reading before they ship.

### 3. Data broker opt-outs

Data brokers sell profiles with a person's name, address, and phone. The plugin works through a list of brokers, one opt-out at a time, and checks back months later, because profiles reappear.

- **A long, recurring journey**, which suits the app.
- **Several open-source tools exist** (DataPurge, da-toolkit, Privotron), and their own notes say broker pages go stale often. Most automate the forms, some by paying a CAPTCHA-solving service.
- **Against:** automating the forms clashes with the "guide, not automate" choice. The user has to enter real personal details for the plugin to search with, which raises what the app stores. Most brokers are US-focused. The broker list needs constant upkeep, like the Gmail catalog but faster.

### 4. Passwords out of Chrome or Google Password Manager

Export saved passwords into Bitwarden, KeePassXC, or another manager, then delete them from Google.

- **Clear and valuable.**
- **Against:** a short job, not a journey. It handles the most sensitive data there is, for little use of the shell.

### 5. Account cleanup

Close the accounts the user no longer uses, found from the Gmail checklist or a password export.

- **Against:** much of it overlaps what the Gmail plugin's guided updates already do, which include deleting an account.

## Summary

| Candidate | Fits the vision | Journey | New for the shell | Past Google | Risk |
| --- | --- | --- | --- | --- | --- |
| Photos move | Yes | Long | Little: large files | No | Low |
| Data requests | Yes | Weeks | Deadlines, sharing between plugins | Yes | Legal wording |
| Data broker opt-outs | Yes | Recurring | Recurring checks | Yes | Personal data, upkeep |
| Passwords | Yes | Short | Little | No | Sensitive data |
| Account cleanup | Yes | Medium | Little | Partly | Overlaps Gmail |

The recommendation is **Data requests** next. It tests the brand and the shell most for the least risk, and it stays a guide. **Photos move** is the safe choice and the one people searching "leave Google" will ask for first, so it is a good third.

On 2026-11-03 Ken chose Data requests first, with Photos move, data broker opt-outs, and passwords kept as later plugins.

## Sources

- [immich-go, which imports a Google Photos Takeout into Immich](https://github.com/test-simulot3/immich-go)
- [google-photos-exif, which fills in dates from the JSON files](https://github.com/coolguy001tv/google-photos-exif)
- [TakePair: a Takeout JSON file is not always the photo it describes](https://dev.to/nekoautomata/a-takeout-sidecar-is-not-automatically-the-photo-it-describes-audit-pairings-with-takepair-3aea)
- [da-toolkit on PyPI](https://pypi.org/project/da-toolkit/)
- [DataPurge, a free data broker opt-out tool](https://iamnottheproduct-com.pages.dev/resources/datapurge-free-data-broker-opt-out-tool)
- [Privotron, on DEV](https://dev.to/mrmemory/data-broken-opt-out-of-the-data-broker-nightmare-with-privotron-and-amazon-q-developer-2omd)
