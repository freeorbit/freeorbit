# Going public: research

Research for making the repo public: the licence, the README, funding, a promotional video, and the website with the update host. Done 2026-11-28 by four web research passes, with sources checked that day. Nothing here is decided. A choice goes to [the decisions log](../log/decisions/) when Ken makes it. Fees, limits, and licences change, so recheck a figure before acting on it. None of this is legal advice.

## What gates the rest

- **The name.** The [vision](../app/vision.md#name) calls Freeorbit the working name until the rename. The domain, the README, the video, the website, and the trademark policy all carry the name, so it is settled first.
- **The licence (Q-075).** The repo has no LICENSE file, and `Cargo.toml` says `UNLICENSED`. Ken holds all the copyright today, so any licence is open now, and only now: after outside contributions, a change needs every contributor.
- **The update host (Q-042).** The address is compiled into every copy (D-ST-025), so it is chosen before the first copy that updates itself.
- **The history.** A scan on 2026-11-28 found no secrets in 561 commits (gitleaks) and no file over 5 MB. 163 commits, `AGENTS.md`, and `.workflow/config.json` carry Ken's personal email address, which a public repo shows.

## Licence

| Option | Stops a closed fork | Third-party plugins under any licence | Corporate comfort | Used by |
| --- | --- | --- | --- | --- |
| MIT, or MIT OR Apache-2.0 | No | Yes | Highest | VS Code, Tauri |
| Apache-2.0 | No | Yes | High, with a patent grant | LocalSend, Jan, Spacedrive |
| MPL-2.0 | Partly: changed files stay open, new closed files may be added | Yes | High | Syncthing, Thunderbird |
| GPL-3.0-or-later | Yes, for what is distributed | Only with a plugin exception | Medium | Bitwarden clients, Zed, GIMP |
| AGPL-3.0-or-later | Yes, hosted copies too | Only with an exception | Low: Google bans it | Signal Desktop, Immich, Joplin |
| EUPL-1.2 | Yes, hosted copies too | Unclear | Medium-low, unfamiliar | eza, Zola |
| Split: GPL core, permissive plugin SDK | Yes, for the core | Yes | Medium-high | Zed, GIMP |
| Source-available: BSL, FSL, PolyForm | Yes | Yes | Not open source | GitButler |

- **Dependencies.** Every Rust dependency is permissive or MPL-2.0, and none of the 7 MPL-2.0 crates is marked incompatible with secondary licences, so every option above works with them. Noto Sans (OFL-1.1) and Lucide (ISC) ship with any licence, with their notices kept. The datarequests.org company list and templates are CC0.
- **Plugins under copyleft.** The FSF counts a host and an in-process plugin as one program, so a compiled-in plugin of a GPL app is GPL. Zed keeps its extension API under Apache-2.0, and GIMP its plugin library under LGPL. A GPLv3 section 7 additional permission can let plugins that use only the plugin API carry any licence.
- **Runtimes.** A Tauri AppImage bundles WebKitGTK (LGPL), so the LGPL text and its source offer ship with it. WebView2 is proprietary, and a GPL app that bundles it for the Microsoft Store leans on the system-library clause. Both are questions for a lawyer.
- **Contributions.** A DCO (a `Signed-off-by` line) with inbound=outbound keeps trust, and makes a later relicence need every contributor. A CLA keeps the relicence option and costs trust: Element's move to AGPL with a CLA drew that criticism.
- **Funding.** No source shows a licence changing donations. Open Source Collective takes only OSI or FSF licences, and AGPL keeps some companies away.
- **Trademark.** No open-source licence grants the name. A short TRADEMARK.md, after Mozilla's, lets distros pass on unmodified builds and makes a modified fork rename.
- **Layout.** A root LICENSE, a COPYING.md that maps folders to licences, `LICENSES/` with each text, SPDX headers, and the `license` fields in `Cargo.toml` and `package.json`. Flathub and winget both read an SPDX licence.

The research recommends the split: GPL-3.0-or-later for the core, shell, and first-party plugins, with a plugin exception; MIT OR Apache-2.0 for `crates/plugin-api`, `packages/plugin-client`, and `packages/ui-kit`; CC BY-SA 4.0 for docs and guides; CC0 for the provider and company data; a DCO; and a TRADEMARK.md. The runner-up is MPL-2.0 for the core, which needs no exception and only partly stops a closed fork.

Questions for a lawyer: the exception's wording, whether runtime-loaded plugins form one work with the core, LGPL inside an AppImage, WebView2 as a system library, and a trademark policy for an unregistered name.

## README

Comparable apps' READMEs, and what each does well:

| App | What it does well |
| --- | --- |
| [Jan](https://github.com/janhq/jan) | Banner, a few badges, a one-line pitch on privacy, a download table by system, then features |
| [Logseq](https://github.com/logseq/logseq) | A "Why" section on privacy and control before the demo, and a Support development section before Contributing |
| [Spacedrive](https://github.com/spacedriveapp/spacedrive) | One plain pitch line, then a links bar: Download, Docs, Discord, Build from source |
| [Bruno](https://github.com/usebruno/bruno) | Its philosophy, offline only, and how it differs, in prose |
| [Immich](https://github.com/immich-app/immich) | A big screenshot at once, a safety note, a feature table by platform |
| [LocalSend](https://github.com/localsend/localsend) | Plain words, a download table by channel, and troubleshooting as an FAQ |
| [Ente](https://github.com/ente-io/ente) | Trust first: its audits, and a Security section |
| [Signal Desktop](https://github.com/signalapp/Signal-Desktop) | Short and calm, with a one-line donation note |

- **Order.** Name and pitch, a hero picture, Download, why it exists and the privacy promise, what it does with screenshots, Support development, Contributing, Licence, Trademarks. GitHub builds the outline from the headings and cuts a README past 500 KiB.
- **Pictures.** `<picture>` with a `prefers-color-scheme: dark` source gives light and dark screenshots. A video dropped into a README through the web editor is hosted by GitHub, up to 10 MB on a free plan, H.264. An MP4 is about a seventh of the same GIF's size.
- **Badges.** Two to six: licence, latest release, downloads, and the build.
- **Elsewhere.** Build steps go in CONTRIBUTING.md, reporting a hole in SECURITY.md, and the long FAQ and guides on the website. GitHub reads CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, and SUPPORT from the root, `.github/`, or `docs/`, and FUNDING.yml from `.github/`.
- **Social preview.** 1280 by 640, under 1 MB.
- **Naming Gmail.** Google allows plain-text mentions that imply no endorsement, and no Google logo or Google mark inside our own names. Keep the plain-text name and the not-affiliated line.

## Funding

| Platform | Fee | Account to give | Notes |
| --- | --- | --- | --- |
| GitHub Sponsors | 0% from personal sponsors | GitHub | The Sponsor button on the repo. Needs a supported country and bank |
| Liberapay | 0%, about 3% card or 5% PayPal processing | Liberapay | Non-profit, no tracking. Recurring only, and donors stay anonymous to us |
| Ko-fi | 0% on one-off tips, 5% on memberships | Not needed | Stripe or PayPal payouts |
| Buy Me a Coffee | 5%, plus payout and international fees | Not needed | Stripe only |
| Open Collective (Open Source Collective) | 10% plus processing | Guest checkout | A public ledger. Requires an organisation repo, ideally two admins |
| Polar | 5% + 50¢ on the starter plan | Not needed | Merchant of record: handles sales tax and VAT |
| Patreon | 10% plus fees | Patreon | Built around memberships |
| Stripe Payment Link | Card fees only | Not needed | Goes in FUNDING.yml as `custom` |

- **What others do.** LocalSend uses only GitHub Sponsors. Syncthing uses a card form, GitHub Sponsors, and Liberapay. KeePassXC uses nearly everything. Immich sells optional supporter keys, with nothing locked for those who don't pay.
- **What works for an end-user app.** Many small gifts from users. Company money goes mostly to libraries. KDE's once-a-year notice, on 1 December, brought near-record months.
- **Grants.** NLnet's Restack and CodeSupply funds, €5,000 to €50,000 for a first grant, next deadline 2027-01-03, and Restack covers privacy-friendly alternatives to closed services. FLOSS/fund, global, applied for with a `funding.json` file. GitHub's Secure Open Source Fund, $10,000. The Prototype Fund is only for people taxed in Germany.
- **Asking in the app.** Never lock a feature, and never ask on first run. A quiet Support entry in About or Settings, at most one notice a year that can be turned off, decided on the device with no check-in, and silence once someone says they gave.
- **To check.** Donations are usually taxable income. Perks for tiers can turn a gift into a sale, with VAT. GitHub asks for a tax form. PayPal shows the donor's name and email.

FUNDING.yml takes `github`, `liberapay`, `ko_fi`, `buy_me_a_coffee`, `open_collective`, `patreon`, `polar`, `thanks_dev`, and up to 4 `custom` addresses.

## Promotional video

| Tool | Licence | Fits |
| --- | --- | --- |
| Remotion | Source-available, free for individuals and companies of up to 3 | React scenes, so ui-kit pieces render as they are |
| Revideo | MIT | Canvas scenes from clips and screenshots, rendered headless |
| Motion Canvas | MIT | Fine animation, built around its editor |
| Editly | MIT | A JSON slideshow through ffmpeg |
| ffmpeg alone | LGPL or GPL | Encoding and simple cuts |

- **Capturing the app.** Playwright can record the React UI in a browser against synthetic scenarios, with Tauri calls stubbed: repeatable and headless, but Chromium is not the app's webview. Recording the real window (tauri-driver with ffmpeg or OBS) is true to the app and fragile. Screenshots of the real app, moved with pans and zooms, are the steadiest.
- **Voice.** Kokoro (Apache-2.0) is the best local voice. Piper is now GPL with a licence per voice. Coqui XTTS is non-commercial only. ElevenLabs needs a paid plan for commercial use. Ken's own voice is the most trusted for a privacy app, and is recorded again when the script changes.
- **Captions** align to the script, with whisper.cpp for timing.
- **Music.** Pixabay needs no credit but can draw YouTube Content ID claims. Kevin MacLeod's is CC BY with credit.
- **Cuts.** A muted loop of 20 to 45 seconds for the README and the site, a 1 to 2 minute explainer with captions, and vertical cuts from the same scenes. YouTube for reach, PeerTube for a copy we control.

The research recommends Playwright clips on synthetic data, composed in Remotion (or Revideo, to stay MIT), with Kokoro or Ken's voice, encoded by ffmpeg, all scripted in the repo and checked against the real window before publishing.

## Website and update host

| Generator | Fits |
| --- | --- |
| Astro with Starlight | React islands, translations built in, and Tauri's own docs use it |
| Docusaurus | React and docs first, awkward for a landing page |
| Hugo | Fastest, Go templates, no React |
| Eleventy, plain HTML | Smallest, with docs and translations by hand |

| Host | Limits | Notes |
| --- | --- | --- |
| GitHub Pages | 1 GB site, about 100 GB a month | Free, own domain, HTTPS |
| Cloudflare Pages | 25 MiB a file, unlimited static requests | Free, own domain. Installers do not fit |
| Netlify | About 15 GB a month free | Too tight for installers |
| Ken's home server | His uplink and uptime | Most control, and his to patch and keep up |

- **Installers** stay on GitHub Releases: 2 GiB a file and no stated bandwidth limit.
- **The update feed.** Tauri reads a static `latest.json` over TLS, with each `.sig` file's text inside it. Served from our own domain with its addresses pointing at the GitHub release files, the address compiled into the app stays ours if the host changes. This answers half of Q-042.
- **Analytics.** None suits a privacy app best, with download counts from the GitHub API and a plain "no trackers" line, as LocalSend does. If wanted, Umami or GoatCounter, without cookies.
- **Where it lives.** A `website/` folder in this repo keeps screenshots, the video, and docs in step with the app, behind path filters. A separate repo keeps clones small and drifts.
- **Sites to learn from.** localsend.org, keepassxc.org, jan.ai, and the Tauri docs.

## Hosting freeorbit.org

The site and the update feed go on freeorbit.org (D-APP-106). The installers stay on GitHub Releases, so the host serves only small files. Researched 2026-11-28.

| Option | Cost | Domain and HTTPS | Feed reliability | Visitor privacy | Moving away |
| --- | --- | --- | --- | --- | --- |
| GitHub Pages, from a separate public site repo | Free | 4 A and 4 AAAA records, `www` redirects, Enforce HTTPS | 100 GB a month and 1 GB site, soft limits | Logs visitor IPs. GitHub already serves the code and installers, so no new party | A DNS change. Deploys from Actions |
| Cloudflare Pages | Free | The apex needs the domain's DNS moved to Cloudflare | A strong CDN | Cloudflare ends TLS and sees all traffic | Cloudflare steers new projects to Workers |
| Netlify | Free, about 15 GB a month | A record or ALIAS, no DNS move | A free site pauses when credits run out | One more US party | A DNS change |
| Codeberg Pages | Free | A, AAAA, and a TXT record | Mid-move to git-pages, with 502 reports on custom domains | EU non-profit | A DNS change |
| A small EU VPS with Caddy | About €3.50 to €5.50 a month | Caddy gets and renews certificates itself | One machine, ours to keep up and patch | Best: our logs, headers, and country | Rsync from CI |
| Ken's home server | Nothing more | Dynamic IP, possible port blocks | Home power and line | Shows the home IP to every copy. A Cloudflare Tunnel hides it, and brings Cloudflare in | |

- **When the feed is down,** copies only find no update. Tauri tries each address in `endpoints` in turn, so a second one, GitHub's `releases/latest/download/latest.json`, keeps updates working if the site is down or the domain is lost. The signature check cannot be turned off, so a lost domain risks availability, not the installers.
- **Private repo.** A free GitHub organisation serves Pages only from a public repo, so the site goes in its own public repo, or waits until this one is public.
- **Caching.** GitHub Pages sends `max-age=600` on everything and takes no custom headers, so latest.json is at most 10 minutes stale. Upload the release files before publishing latest.json. Keep the hero video near 5 MB, since 20 MB at 5,000 views is GitHub's soft cap.
- **Protect the domain.** Auto-renew for several years, the registrar's transfer lock, 2FA, and a recovery email not on freeorbit.org. DNSSEC (.org supports it), and a CAA record for `letsencrypt.org`. The registrar is DreamHost. Its DNS takes A, AAAA, TXT, MX, and CAA records, and its panel has 2FA (an app or a YubiKey). Its own nameservers do not do DNSSEC: that needs DNS moved to another host, such as deSEC, with DreamHost support adding the DS record.
- **Email for security@ and hello@.** ImprovMX forwards for free (25 aliases, no sending). Migadu Micro is a real mailbox for $19 a year, so a reply can come from security@. Forward Email's free plan shows the forwarding address publicly. Cloudflare Email Routing needs Cloudflare DNS.

The research recommends GitHub Pages from a separate public repo, with DNS at the registrar and the GitHub fallback endpoint. The runner-up is an EU VPS with Caddy, for control of logs and headers. Either way the domain is ours, so moving between them needs no app release.
