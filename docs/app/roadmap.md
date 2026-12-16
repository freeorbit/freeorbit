# Roadmap

Where Freeorbit is going, with no dates. freeorbit.org's roadmap page shows the five lists below as written here, so each line is in plain words for a visitor (D-APP-136).

- **Ideas** are the catalog's Coming later, in `apps/desktop/src/routes/catalog/later.ts`, and a test checks the two match.
- **Sources** says why each line is here; the site does not show it. The research behind it is [roadmap.md](../research/roadmap.md).

## Done

- **A home for every job.** A catalog that shows what a plugin will use before you install it, and lets you turn it off, uninstall it, or delete its data.
- **Pause any time.** Every move keeps its place through restarts, and offers to take you back.
- **Your data, kept safe.** Encrypted backups, restore on a new computer, a data folder you choose, and one button that removes every sign-in Freeorbit saved.
- **Leave Gmail.** Uplink moves your mail, contacts, and calendar to a provider you pick, finds the services tied to your old address, most important first, with step-by-step guides for banks, phone companies, and government services in six countries, tells your contacts, and retires Gmail when you are ready.
- **Ask what they hold.** Downlink writes the requests the GDPR and the UK GDPR give you, and keeps every deadline, reminder, and complaint.
- **An assistant, only if you want one.** On your computer, on another one, a cloud service, or Claude for guides, within a cap you set.
- **Make it yours.** Two looks, Nebula and Breeze, each light and dark, solid panels if you prefer them to glass, your own title bar or the system's, a sidebar that folds to its icons, reduce motion, and a short setup when you first start.
- **Updates in the app.** Turn update checks on, and Freeorbit offers each signed release, shows what changed, and installs it with your data kept.
- **Open to everyone.** The source is public, with releases for Linux and Windows, a short film of a move, and a support note in the app at most once a year.

## Now

- **Flatpak.** Freeorbit on Flathub, updated by your system like any other app.
- **A clearer list in Uplink.** The services still to move count only the ones that matter most, and lead with how many already have a guide.

## Next

- **Community looks and themes.** Find, install, and make looks for Freeorbit.
- **The site in more languages,** translated by people who speak them.

## Later

- **macOS.**
- **More countries in Downlink,** one law at a time.
- **Deadlines in your calendar:** a calendar file for each request's due date.
- **One request to many companies,** each still sent by you.
- **Several mailboxes in one move** with Uplink.
- **Community plugins and guides,** once they can be signed, reviewed, and kept apart from your data.

## Ideas

- **Leave Google Drive.** Your files, moved to storage you choose.
- **Leave Google Photos.** Every photo and album, with their dates kept.
- **Leave Outlook or Yahoo mail.** Uplink's move, for another mailbox.
- **Crosslink.** Your passwords, passkeys, and two-factor codes, moved to apps you choose.

## Sources

| Line | Why it is here |
| --- | --- |
| Done | docs/log/chunks-done.md, to CH-91 |
| Updates in the app | APP-20, CH-91, Q-056: 0.1.0 installed 0.2.0 on Linux with its data kept, 2026-12-07; Windows and the GitHub fallback are still to check |
| Now | The build order's next chunks, in plain words (D-APP-172): CH-71, CH-80 |
| Flatpak | D-APP-169, CH-71 |
| A clearer list in Uplink | CH-80, D-GM-228, D-GM-232 |
| Community looks and themes | Chunk 36, APP-40 to APP-43, D-APP-128 |
| The site in more languages | D-APP-126 |
| macOS | D-APP-006, Q-154, research/macos.md |
| Downlink's later lines | docs/plugins/downlink/overview.md, research/data-requests.md |
| Several mailboxes | docs/plugins/uplink/overview.md |
| Community plugins and guides | APP-28, Q-075 to Q-077 |
| Ideas | Q-070, research/next-plugin.md, research/roadmap.md; Crosslink, D-PW-038 |

Left out on purpose (research/roadmap.md): Windows code signing (D-ST-079), logging in to a service for you, any telemetry, a model in the installer, and data broker opt-outs. Real-provider checks and a run on real Windows are work before they are promises, so they stay in the open questions. The legal reading's fixes shipped in CH-89 (D-DR-084).
