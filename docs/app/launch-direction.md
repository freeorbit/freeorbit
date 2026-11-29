# Launch direction

What the README (CH-49), the website (CH-50), and the videos (CH-51) say and show, decided in CH-54. The research behind it is in [launch-direction.md](../research/launch-direction.md). Each picture named here is an entry in `media/shots.json`, shot by `pnpm media:capture` ([media-capture.md](media-capture.md)).

## The pitch

**Take your digital life back** leads the README, the site's hero, and the videos' end card (D-APP-117). Under it: a free desktop app that puts your data and your choices back in your hands. The trust line under it: Free (GPL) · No account · No tracking · Works offline.

## The website

The landing page, in this order (D-APP-119):

| # | Section | What it holds | Pictures |
| --- | --- | --- | --- |
| 1 | Nav | Tour, a Plugins menu, Docs, Privacy, Donate, a More menu, the source on GitHub as an icon, the theme, and Download (D-APP-138) | |
| 2 | Hero | The headline, a download button for the visitor's system with other downloads beside it, the trust line, and the hero loop (D-APP-118) | the hero loop, `uplink-archive` as its poster |
| 3 | How it works | Three steps: pick a service, move your data, update everything tied to it | `catalog`, `uplink-copying`, `uplink-checklist` |
| 4 | The plugins | An Uplink card, leaving Gmail at your own pace, and a Downlink card | `uplink-move`, `downlink-request` |
| 5 | The privacy promise | Nothing leaves your computer unless you say so; no trackers; the assistant optional, local or cloud; links to the source and the privacy page | `first-run` |
| 6 | The explainer | Click to play, self-hosted, with captions; also at the top of the tour | the explainer's first card as its poster |
| 7 | FAQ | Moving email first, then safety, the assistant, and other systems | |
| 8 | Help out | Donate, translate, write a plugin | |
| 9 | Footer | Download, Docs, Privacy, Changelog, Source, Licence, Donate | |

- **The loop.** Muted, in a plain window frame, from a poster image, loaded and played only when it scrolls into view. A visitor with reduced motion sees the poster.
- **No third parties.** Video, fonts, and pictures are served by the site itself. No YouTube embed and no analytics.
- **Other pages.** Download, Privacy, and Docs; the changelog and releases link to GitHub.

## The hero loop

About 23 seconds, muted, a few words on screen, looping back to the start (D-APP-120). The scenes, in order (D-APP-137):

| Scene | Words on screen | From |
| --- | --- | --- |
| Uplink: the Gmail archive | Your Gmail | `uplink-archive` |
| The copy climbing | moves, every message | `uplink-copying` |
| Services tied to the old address, ticked one by one | with every service | `uplink-checklist` |
| Downlink: a request letter, then its deadline | Ask companies what they hold, and keep every deadline | `downlink-letter`, `downlink-deadline` |
| The name and freeorbit.org | Take your digital life back | |

## The explainer

About 100 seconds of real screens with hand-written captions, no voice and no music (D-APP-137). Nothing is drawn on the video: each caption leads with its scene's label, small and blue, then the sentence (D-APP-141). A voice can be added later over the same captions. The scenes, in order:

| Part | Scenes | From |
| --- | --- | --- |
| The problem | Years of email, hundreds of services, one company; leaving feels too big to start | |
| What Freeorbit is | Free, on your computer, one service at a time | `first-run`, `catalog` |
| Uplink | The archive, a provider, the copy, the check, the services, telling your contacts, finishing | `uplink-archive`, `uplink-provider`, `uplink-copying`, `uplink-check`, `uplink-checklist`, `uplink-tell`, `uplink-finish` |
| Downlink | Pick companies, the request written for you, every deadline kept | `downlink-companies`, `downlink-letter`, `downlink-deadline` |
| The assistant | Optional, off until turned on, on your computer or a cloud service you choose | `assistant-settings` |
| The close | No account, no tracking, free software; freeorbit.org, Linux and Windows | |

## Making them

`pnpm media:video` makes both from what `pnpm media:capture` took, as [media-capture.md](media-capture.md#the-videos) says. The exact words, captions, and seconds of each scene are in `media/videos.json`, so a change to the script is a change there.

## The README

The order from [launch-prep.md](../research/launch-prep.md#readme): the headline, a links bar to the site (D-APP-143), the hero loop as an animated WebP linking to the explainer (D-APP-137), Download, why it exists with the privacy promise, what it does with `uplink-move` and `downlink-request` in light and dark, supported systems, a short FAQ matching the site's, Build from source, Support development, Contributing, Licence, Trademarks.

The site's fact check reads the README, so it names no provider or Coming later idea by hand.
