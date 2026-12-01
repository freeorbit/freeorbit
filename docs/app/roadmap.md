# Roadmap

Where Freeorbit is going, with no dates. freeorbit.org's roadmap page shows the five lists below as written here, so each line is in plain words for a visitor (D-APP-136).

- **Ideas** are the catalog's Coming later, in `apps/desktop/src/routes/catalog/later.ts`, and a test checks the two match.
- **Sources** says why each line is here; the site does not show it. The research behind it is [roadmap.md](../research/roadmap.md).

## Done

- **A home for every job.** A catalog that shows what a plugin will use before you install it, and lets you turn it off, uninstall it, or delete its data.
- **Pause any time.** Every move keeps its place through restarts, and offers to take you back.
- **Your data, kept safe.** Encrypted backups, restore on a new computer, and a data folder you choose.
- **Leave Gmail.** Uplink moves your mail, contacts, and calendar to a provider you pick, finds the services tied to your old address, most important first, tells your contacts, and retires Gmail when you are ready.
- **Ask what they hold.** Downlink writes the requests the GDPR and the UK GDPR give you, and keeps every deadline, reminder, and complaint.
- **An assistant, only if you want one.** On your computer, on another one, a cloud service, or Claude for guides, within a cap you set.
- **Make it yours.** Two looks, light and dark, your own title bar or the system's, reduce motion, and signed updates.

## Now

- **A short video** of a move, with captions and no voice.
- **A fuller README,** with the video at the top.
- **Support in the app,** in About, with at most one reminder a year.
- **Going public:** the source open to everyone, and the first public release.

## Next

- **Updates between releases.** The app updates itself once there are two public releases to move between.
- **Community looks and themes.** Find, install, and make looks for Freeorbit.
- **The site in more languages,** translated by people who speak them.
- **Arch Linux and Flatpak.** Freeorbit in the AUR and on Flathub, updated by your system like any other app.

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
- **Move your passwords out of Chrome.** Into a password manager you choose, then out of Google.

## Sources

| Line | Why it is here |
| --- | --- |
| Done | docs/log/chunks-done.md, to CH-67 |
| Now | The build order: CH-51, CH-65, CH-52, CH-53 |
| Updates between releases | 19j, Q-056: no copy updates itself until the repo is public and two releases exist |
| Community looks and themes | Chunk 36, APP-40 to APP-43, D-APP-128 |
| The site in more languages | D-APP-126 |
| Arch Linux and Flatpak | D-APP-152, CH-70, CH-71 |
| macOS | D-APP-006, Q-154 |
| Downlink's later lines | docs/plugins/downlink/overview.md, research/data-requests.md |
| Several mailboxes | docs/plugins/uplink/overview.md |
| Community plugins and guides | APP-28, Q-075 to Q-077 |
| Ideas | Q-070, research/next-plugin.md, research/roadmap.md |

Left out on purpose (research/roadmap.md): Windows code signing (D-ST-079), logging in to a service for you, any telemetry, a model in the installer, and data broker opt-outs. Real-provider checks, a legal reading of Downlink's letters, and a run on real Windows are work before they are promises, so they stay in the open questions.
