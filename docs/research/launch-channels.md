# Launch channels: where to tell people

Research for CH-82 (Q-162): where Freeorbit can be shown to people who care about leaving big platforms, and to people who might help build it. Done 2026-12-04 by web searches, each community's own rules page where it could be read, and the Lemmy API. Reddit blocks automated reads, so its rules here come from third-party trackers and must be checked on the sidebar before posting. Nothing here is decided. Rules change often, more so in 2026, so recheck a channel's rules on the day.

The goal is like-minded people and contributors. Funding is welcome but not the message.

## Checklist

Where each step of [A possible order](#a-possible-order) stands. Updated 2026-12-04.

| # | Step | Status | Next |
| --- | --- | --- | --- |
| 1 | Readiness: Discussions, ten repo topics, twelve starter issues (373 to 384), "How you can help" in CONTRIBUTING.md | Done 2026-12-04 (PR 385) | Answer the first questions and pull requests |
| 2a | GitHub topics | Done 2026-12-04 | None |
| 2b | Up For Grabs | Waiting: [up-for-grabs/up-for-grabs.net#6561](https://github.com/up-for-grabs/up-for-grabs.net/pull/6561) opened 2026-12-04, preview build passed | Their maintainers review and merge it |
| 2c | AlternativeTo | Waiting: submitted by Ken 2026-12-04 | AlternativeTo reviews it; then suggest it as an alternative on the Gmail and Google Takeout pages |
| 2d | goodfirstissue.dev | Not yet: needs at least 10 contributors (1 today) | Submit their form at 10 |
| 2e | awesome-privacy | Not yet: open from late April 2027, with real users | A pull request then |
| 3a | Lemmy account | Waiting: Ken's programming.dev sign-up application is pending | Once approved, comment on a few threads before posting |
| 3b | Lemmy post: degoogle@lemmy.ml | To do, after 3a | Ken writes and posts it, with the AI line |
| 3c | Lemmy post: privacy@lemmy.ml, the Downlink angle | To do, a few days after 3b | Ken writes and posts it |
| 4 | Hacker News Show HN | To do, after Lemmy | Ken writes it by hand, on a weekday he can stay for |
| 5 | Reddit: r/degoogle, r/privacy, r/TrueOpenSource | To do, after Show HN | Modmail each first |
| 6 | Linux news tips and a Mastodon account | To do, after the first wave | Quote what people said |
| 7 | Partners: Datenanfragen.de, mail providers' communities | To do | Contact Datenanfragen.de about sharing company data |

## What changed in 2026

Most developer and privacy communities tightened their rules this year, because of a flood of AI-built projects. Freeorbit is AI-built and has one maintainer, and the README says so. That decides more than any other fact which channels are open.

- **Hacker News.** Its guidelines now say: "Don't post generated text or AI-edited text." The Show HN text and every reply must be written by Ken himself. Show HN also asks for something non-trivial, "deeply personal", and not a quickly generated one-off. Show HN volume tripled in early 2026, and many generated projects sit at one point. AI use itself is allowed.
- **Privacy Guides forum.** Since 2026-10-31 its Project Showcase takes posts only from verified users, and only projects already recommended on privacyguides.org can be verified. Self-promotion anywhere else is removed. The existing draft's Privacy Guides post is no longer possible. Its Lemmy community has the same rule.
- **r/opensource.** Since 2026-10-24 it bans projects made with AI, and projects without several contributors, a year of upkeep, and a user community. Freeorbit fails every part. The split-off r/TrueOpenSource is AI-tolerant, but its rules were not found.
- **r/selfhosted.** New projects under three months old go only in a weekly New Project megathread, with an AI-involvement line in the template. Freeorbit is not self-hosted software, so the fit is weak anyway.
- **Flathub.** It banned AI-made apps in May 2026, then in October replaced the ban with disclosure. The manifest and the submission pull request must not be AI-written, and reviewers can still refuse an app for how much of it was generated.
- **Lobsters.** Invite only, and new users may not post their own work for their first 70 days. Not a launch channel.

## Before posting: is the repo ready for contributors?

People who come to help find nothing to pick up today. On 2026-12-04 the repo had no open issues, no topics, and GitHub Discussions off. The same day it got Discussions, ten topics, twelve starter issues, and a "How you can help" section (PR 385). A post that asks for contributors works only if the first visit gives them a way in.

- **5 to 10 open issues labelled `good first issue`**, each self-contained, with pointers to the files. Up For Grabs and goodfirstissue.dev list a project only when it has such issues, and both take a pull request to add one.
- **Repo topics**, such as `privacy`, `gmail`, `degoogle`, `gdpr`, `tauri`, `rust`, `desktop-app`, and `email-migration`, so GitHub search and topic pages find it.
- **One place to talk:** GitHub Discussions, or a Matrix room. Lemmy and Mastodon replies are not a home.
- **A plain "How you can help" section** in CONTRIBUTING.md: guides for more services and countries, translations, testing on more Linux systems and Windows, and a macOS build. Guides and testing need no Rust, which widens who can help.

## Channels that fit

Ordered by fit with the goal. Audience figures are a snapshot.

| Channel | Who is there | Fit | What its rules ask | AI stance |
| --- | --- | --- | --- | --- |
| Hacker News, Show HN | Developers, privacy-minded technical users | High for contributors | A thing people can run now, no signup. Title starts "Show HN". No asking friends to upvote. One post; a repost only for a major overhaul | Text must be Ken's own words. AI-built projects are allowed, but face sceptical comments |
| r/degoogle | People leaving Google | Highest for users | Third-party trackers report promotion only in a Degoogle Showcase megathread or with mod permission, with a `[DEV]` prefix when affiliated. Unverified: check the sidebar, and modmail first | Not found |
| degoogle@lemmy.ml | Same, on Lemmy, about 1,000 active a month | High | "No advertising unless it is very relevant and justified" | Not stated |
| privacy@lemmy.ml | About 5,600 active a month | High for Downlink | Do not promote proprietary software. Reposts a couple of weeks apart | Not stated |
| opensource@lemmy.ml | About 4,400 active a month | Medium, and for contributors | Posts must be relevant to the open source ideology | Not stated |
| linux@lemmy.ml, linux@lemmy.world | About 5,300 and 1,200 active a month | Medium: a Linux desktop app | On topic for Linux. lemmy.world forbids excessive self-promotion | Not stated |
| r/privacy | Very large privacy audience | High for Downlink, if allowed | Trackers disagree: restricted, mod permission, or banned. Modmail before posting | Not found |
| r/TrueOpenSource | Developers who left r/opensource, AI-tolerant | Medium for contributors | Not found: read the sidebar | Said to allow AI projects |
| Mastodon, a Freeorbit account | FOSS and privacy people; Fosstodon is a hub | Medium, slow and steady | Instance rules. Hashtags are how posts are found: #FOSS, #degoogle, #privacy, #GDPR, #Linux, #RustLang, #Tauri | Instance by instance |
| It's FOSS news, OMG! Ubuntu, LinuxLinks, OSnews, Linux Today | Linux desktop readers | Medium: one article reaches many | A tip form. No promise of coverage | Not stated |
| AlternativeTo | People searching "Gmail alternative" and similar | Medium, long-lasting | Suggest an app after signing up; listed after review. Add it as an alternative to Gmail Takeout tools and to data-request tools | Not stated |
| awesome-privacy (pluja, about 20,000 stars, active) | Privacy readers | Medium, long-lasting, from late April 2027 | A pull request editing one YAML file. An entry needs 6 months of steady work, counted from when the code started (2026-10-27), and real users; self-submissions are fine when disclosed | Not stated |
| Up For Grabs | New contributors looking for a first issue | High for contributors | A pull request adding one YAML file; needs labelled issues and a maintainer who guides newcomers | Not stated |
| goodfirstissue.dev | Same | Later | A form. Needs at least 3 labelled issues and at least 10 contributors | Not stated |
| Rust users forum, "What's everyone working on this week" | Rust developers | Medium for contributors | A weekly thread; a short reply | Not stated |
| This Week in Rust, Project/Tooling Updates | Rust developers | Low to medium | A pull request linking a post about the project, such as how it was built. Its "CFP - Projects" section for finding contributors was removed | Not stated |
| Datenanfragen.de e.V. (datarequests.org) | The non-profit behind the open company database for GDPR requests | High for Downlink, a partner not a channel | Contact the association. Freeorbit's company list and theirs overlap, so sharing fixes back is a natural start | Not stated |
| Mail providers' communities (Proton, Tuta, Posteo, mailbox.org) | People about to leave Gmail | Medium | Each provider's forum or subreddit rules. Uplink sends people to them, which is a reason for them to mention it | Not stated |
| Podcasts and video: Techlore, Late Night Linux, Linux Unplugged | Privacy and Linux listeners | Low odds, high reach | No submission form found; contact through each site | Not stated |

## Not a fit now

- **Privacy Guides forum and its Lemmy community.** Only for tools already on privacyguides.org. Listing is a separate, long process through their forum, worth starting only once the app has users.
- **r/opensource.** Banned on three counts.
- **selfhosted@lemmy.world and r/selfhosted.** Freeorbit is not self-hosted. Lemmy's community also asks for a 30-day-old account with real participation and an `[AIP]` tag.
- **Lobsters.** Invite only, 70 days before self-promotion.
- **Product Hunt.** Free, but its audience is startup and SaaS buyers, not privacy users or contributors.
- **Flathub, for now.** A distribution channel, not promotion. Possible under the October 2026 disclosure rule, but the manifest and pull request must be written by hand. Packaging comes first.
- **FOSDEM 2027 (30 and 31 January).** Main-track and most devroom deadlines passed in November and December 2026. A lightning slot would need a late yes from a devroom. FOSDEM 2028 is the realistic aim.

## How to post well

- **Say who made it and how, first.** Every community above tightened against undisclosed AI work. A plain line, such as "One maintainer, most of the code written with Claude from my designs, every change reviewed", disarms more than it costs. The README already says this.
- **Write each post by hand,** at least for Hacker News, where generated or AI-edited text breaks the guidelines. The 2026-12-03 drafts are a list of facts to draw on, not text to paste.
- **Lead with the problem, not the app.** "Leaving Gmail was easy; finding the 200 accounts tied to it was not" is the story every channel responds to.
- **One post per community, days apart,** and stay to answer for the first day. Hacker News judges a Show HN by whether the maker is there to discuss it.
- **Ask for one specific kind of help in each post:** guides for a country, testing on a distribution, a translation. A broad "contributors welcome" draws nobody.
- **Do not ask anyone to upvote.** Hacker News and Reddit both treat it as manipulation.

## A possible order

1. **Readiness:** issues, topics, Discussions or Matrix, and a "How you can help" section.
2. **Lasting listings,** which need no launch day: AlternativeTo, Up For Grabs, and GitHub topics now; goodfirstissue.dev at 10 contributors, and awesome-privacy from late April 2027.
3. **Lemmy:** degoogle@lemmy.ml, then privacy@lemmy.ml with the Downlink angle, a few days apart, from Ken's own account on programming.dev. That instance suits a developer showing their project, and it does not block lemmy.ml. Every large instance asks for a sign-up application. Smaller and friendlier, so a good place to hear what people ask before the bigger posts.
4. **Hacker News Show HN,** written by Ken, on a weekday when he can stay for the day.
5. **Reddit,** only after modmail: r/degoogle's showcase, r/privacy if its mods agree, r/TrueOpenSource.
6. **Linux news tips and a Mastodon account,** after the first wave, quoting what people said.
7. **Partners:** Datenanfragen.de, and mail providers' communities.

## Paid options, kept for later

None is planned. Kept so a later choice starts from facts.

| Option | What it is | Cost found | Note |
| --- | --- | --- | --- |
| EthicalAds | A cookie-free developer ad network that targets by page content, not by person | Per thousand views; 10% off at $3,000, 15% off at $25,000 | Fits Freeorbit's no-tracking stance. Its community-ads programme gives some free space to open source projects; ask whether Freeorbit qualifies |
| Reddit ads | Promoted posts aimed at subreddits | Not checked | Tracking-based, which sits badly with "No tracking" |
| Newsletter sponsorships | A paid slot in a developer or privacy newsletter | Not checked | Read by people who already chose that topic |
| Product Hunt paid add-ons | A followed link and placement extras | Not checked | The launch itself is free; the audience is a poor fit |

## Funding, on the side

Not the message, but open now and dated:

- **NLnet.** The NGI Zero Commons Fund closed on 1 June 2026. NLnet's calls resumed as the Open Internet Stack on 3 September 2026, with deadlines on the third day of every other odd month. 3 November 2026 has passed, so the next is likely 3 January 2027, inferred from that schedule. Earlier grants ran from €5,000 to €50,000 a project.
- **FUNDING.yml** is already in the repo, so the Sponsor button shows. The platforms are compared in [launch-prep.md](launch-prep.md#funding).

## Sources

- Hacker News: [Show HN guidelines](https://news.ycombinator.com/showhn.html), [guidelines](https://news.ycombinator.com/newsguidelines.html), [discussion of generated Show HNs](https://news.ycombinator.com/item?id=50652178).
- Privacy Guides: [Update to Project Showcase posting policy](https://discuss.privacyguides.net/t/update-to-project-showcase-posting-policy/41893), 2026-10-31, and [About the Project Showcase category](https://discuss.privacyguides.net/t/about-the-project-showcase-category/114), updated 2026-12-03.
- r/opensource: [Help Net Security](https://www.helpnetsecurity.com/2026/10/26/reddit-r-opensource-ai-ban), [Tom's Hardware](https://www.tomshardware.com/tech-industry/artificial-intelligence/reddits-r-opensource-bans-ai-made-and-ai-focused-projects-also-bans-non-english-speakers-sweeping-new-rules-spark-backlash-over-linux-kernel-contributions-and-solo-developers), [Linux Magazine](https://www.linux-magazine.com/Online/News/r-opensource-Bans-AI-Assisted-and-AI-Related-Projects/(tagID)/152).
- r/selfhosted: [Q2 2026 rules update](https://dev.to/mcgregor_c2ef8e78244eb422/rselfhosted-q2-2026-quarter-update-revisiting-rules-what-every-self-hoster-needs-to-know-plus-566k).
- Reddit rule trackers, unverified: [r/degoogle on Thread Otter](https://www.threadotter.com/subreddit-rules/degoogle), [r/degoogle on RankHog](https://rankhog.com/subreddits/degoogle), [r/privacy on Thread Otter](https://www.threadotter.com/subreddit-rules/privacy), [r/privacy on ReplyHey](https://www.replyhey.com/subreddits/privacy).
- Lemmy: community descriptions read from each instance's API, `/api/v3/community?name=`, on 2026-12-04; [selfhosted@lemmy.world rules](https://lemmy.world/post/48725669).
- Lobsters: [about](https://lobste.rs/about).
- Flathub: [GamingOnLinux, May 2026](https://www.gamingonlinux.com/2026/05/flathub-moves-to-ban-nearly-all-apps-and-submissions-made-with-generative-ai/), [GamingOnLinux, October 2026](https://www.gamingonlinux.com/2026/10/flathub-walked-back-their-generative-ai-ban-replaced-with-a-disclosure-policy/).
- Linux news: [It's FOSS news](https://news.itsfoss.com/contact-us), [OMG! Ubuntu tip](https://omgubuntu.co.uk/tip), [LinuxLinks](https://www.linuxlinks.com/submit-news/), [OSnews](https://www.osnews.com/submit/).
- Listings: [AlternativeTo FAQ](https://alternativeto.net/faq), [awesome-privacy](https://github.com/pluja/awesome-privacy), [Up For Grabs](https://up-for-grabs.net/), [goodfirstissue.dev](https://github.com/deepsourcecorp/good-first-issue), [awesome-privacy entry rules](https://github.com/pluja/awesome-privacy/blob/main/misc/Contributing.md), [Up For Grabs listing guide](https://github.com/up-for-grabs/up-for-grabs.net/blob/gh-pages/docs/list-a-project.md).
- Rust: [This Week in Rust README](https://github.com/rust-lang/this-week-in-rust), [What's everyone working on this week](https://users.rust-lang.org/t/whats-everyone-working-on-this-week-25-2026/140724).
- Datenanfragen.de: [datarequests.org](https://www.datarequests.org/), [company data](https://github.com/datenanfragen/data).
- Techlore: [podcasts](https://techlore.tech/podcasts/).
- FOSDEM: [2027 call for devrooms](https://fosdem.org/2027/news/call-for-devrooms/).
- NLnet: [calls resume](https://nlnet.nl/news/2026/20260601-call.html), [Commons Fund](https://www.nlnet.nl/commonsfund).
- EthicalAds: [advertiser FAQ](https://www.ethicalads.io/advertisers/faq/).
- Mastodon: [FEDIDEVS open source accounts](https://fedidevs.com/opensource/).
