# Roadmap research

Candidates for the public roadmap, researched 2026-11-29 for CH-68 from the repo's docs and the web. Nothing here is decided: the roadmap itself is [roadmap.md](../app/roadmap.md). [repo] marks a candidate from the project's docs, [web] one from web research only.

## Shipped, by 2026-11-29 [repo]

- **The app.** A catalog that shows what a plugin will use before you install it; turn off, uninstall, and delete a plugin's data; journeys that pause and resume across restarts; backup and restore; moving the data folder; signed updates; two looks with themes, the app's own title bar, a sidebar that folds to icons, and Settings in sections.
- **Uplink.** A Takeout archive or IMAP; five providers compared; mail, contacts, and calendar moved, then checked; forwarding and filters; a scan with categories, one row per company, and a suggested order; guides, your own guides, and Claude's under a cap; Tell your contacts; a final backup; Gmail kept dormant or deleted on Google's page; services sent to Downlink.
- **Downlink.** GDPR and UK GDPR requests for access, erasure, objection, and correction; a company list or your own; letters you edit and send; deadlines, ID pauses, extensions, reminders, complaints, closing, a later erasure check, and an export.
- **The assistant.** Off at first: a local model, Ollama elsewhere, a cloud service, or Claude; per-plugin help and tool permissions; your own tool servers.

## Launch, from the build order [repo]

CH-51, a muted hero loop and a short captioned explainer (D-APP-121); CH-65, a fuller README; CH-52, a Support entry in About with at most one notice a year (D-APP-104); CH-53, going public, with private vulnerability reporting, the NLnet Restack application, and the launch posts.

## Planned or clearly needed [repo]

| Candidate | Source |
| --- | --- |
| Updates between real releases: no copy updates itself until the repo is public and two releases exist | architecture.md, 19j, Q-056 |
| Community looks and themes | build-order.md, chunk 36, APP-40 to APP-43, D-APP-128 |
| Checks on real providers and a real Takeout; everything passes on synthetic data today | Q-047, Q-083 to Q-096 |
| A legal reading of Downlink's letters | Q-079, Q-081, D-APP-133 |
| Proven on a real Windows machine, Snap Layouts | Q-055, Q-058, Q-060, Q-153 |
| The site in more languages, as a contributor task | D-APP-126, launch-direction.md |
| Downlink: more countries' laws, one at a time; a calendar file per due date; one request to many companies | plugins/downlink/overview.md, research/data-requests.md |
| Uplink: several mailboxes in one journey; filters imported for you; a shared family checklist | plugins/uplink/overview.md |
| macOS, later; its title bar waits on a Mac | D-APP-006, Q-154 |

App translation is in no repo doc, so only the site's is planned.

## Plugin ideas, ranked by evidence

1. **Leave Google Photos** [repo + web]. In the catalog's Coming later, and [next-plugin.md](next-plugin.md) calls it the one people leaving Google ask for first. Takeout keeps photo dates in sidecar files that often fail to pair, so many fixer tools exist ([GPTH Neo](https://github.com/Xentraxx/GooglePhotosTakeoutHelper_Neo), [an exiftool forum thread](https://exiftool.org/forum/index.php?msg=75065), [Immich](https://github.com/immich-app/immich/discussions/1340)). It reuses the Takeout work and runs locally.
2. **Leave Google Drive** [repo + web]. In Coming later; shares the Takeout path.
3. **Another email source: Outlook, Hotmail, Yahoo** [web]. Uplink already copies over IMAP with app passwords; [Proton's Easy Switch](https://proton.me/support/easy-switch) imports from all three, which shows the demand. Uplink's scope today is one Gmail mailbox.
4. **Community plugins** [repo: APP-28, Q-075]. Need signing, review, and a sandbox.
5. **A community catalog of service guides** [repo: Q-076, Q-077]. Depends on Q-075.
6. **Passwords out of Chrome** [repo: ideas.md, next-plugin.md; web: [Chrome exports a CSV](https://proton.me/support/pass-import-chrome)]. A short job with the most sensitive data, rated low.
7. **Data broker opt-outs** [repo: ideas.md; web]. Mozilla ended its Monitor Plus removal service in December 2025 ([Mozilla](https://support.mozilla.org/en-US/kb/monitor-plus-shutting-down)); California's [DROP](https://privacy.ca.gov/drop/) covers 500+ brokers; [Permission Slip](https://innovation.consumerreports.org/how-does-permission-slip-work/) acts as the user's agent. US-centred, needs constant upkeep, and clashes with guiding rather than automating.
8. **Calendar and Contacts on their own, YouTube subscriptions, Android device accounts** [repo: ideas.md].
9. **Close the services you no longer use** [repo: next-plugin.md]. Overlaps Uplink's guided delete.

Comparable products: [Mine](https://help.portal.saymine.com/knowledge/email-discovery-faq) scans an inbox in the cloud; Freeorbit does the same on your computer. The [Data Transfer Project](https://github.com/dtinit) has no consumer roadmap. Now, Next, Later without dates exists so no one expects a date to be met ([its origin](https://echai.ventures/startingup/r/why-i-invented-the-now-next-later-roadmap--bc-r252)).

## What the roadmap must not say [repo]

- Windows code signing: not planned (D-ST-079, D-WF-033).
- macOS as next: it is later (D-APP-006, Q-154).
- Logging in to a service to change your email, or sending a request for you: ruled out.
- Any telemetry, a mail client, legal advice, or a model in the installer.
- Community plugins in the first build.
- Deadline notices with the app closed: still open (Q-080).
- The plugin after Downlink: still open (Q-070), so Photos and Drive are being considered, not next.
