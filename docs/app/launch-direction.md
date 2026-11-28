# Launch direction

What the README (CH-49), the website (CH-50), and the videos (CH-51) say and show, decided in CH-54. The research behind it is in [launch-direction.md](../research/launch-direction.md). Each picture named here is an entry in `media/shots.json`, shot by `pnpm media:capture` ([media-capture.md](media-capture.md)).

## The pitch

**Take your digital life back** leads the README, the site's hero, and the videos' end card (D-APP-117). Under it: a free desktop app that puts your data and your choices back in your hands. The trust line under it: Free (GPL) · No account · No tracking · Works offline.

## The website

The landing page, in this order (D-APP-119):

| # | Section | What it holds | Pictures |
| --- | --- | --- | --- |
| 1 | Nav | Download, How it works, Privacy, Docs, Source, Donate | |
| 2 | Hero | The headline, a download button for the visitor's system with other downloads beside it, the trust line, and the hero loop (D-APP-118) | the hero loop, `first-run` as its poster |
| 3 | How it works | Three steps: pick a service, move your data, update everything tied to it | `catalog`, `uplink-copying`, `uplink-checklist` |
| 4 | The plugins | An Uplink card, leaving Gmail at your own pace, and a Downlink card | `uplink-move`, `downlink-request` |
| 5 | The privacy promise | Nothing leaves your computer unless you say so; no trackers; the assistant optional, local or cloud; links to the source and the privacy page | `first-run` |
| 6 | The explainer | Click to play, self-hosted, with captions | |
| 7 | FAQ | Moving email first, then safety, the assistant, and other systems | |
| 8 | Help out | Donate, translate, write a plugin | |
| 9 | Footer | Download, Docs, Privacy, Changelog, Source, Licence, Donate | |

- **The loop.** Muted, in a plain window frame, from a poster image, loaded and played only when it scrolls into view. A visitor with reduced motion sees the poster.
- **No third parties.** Video, fonts, and pictures are served by the site itself. No YouTube embed and no analytics.
- **Other pages.** Download, Privacy, and Docs; the changelog and releases link to GitHub.

## The hero loop

About 24 seconds, muted, a few words on screen, looping back to the start (D-APP-120).

| Time | Scene | Words on screen | From |
| --- | --- | --- | --- |
| 0–4 s | Uplink: choose the Gmail archive | Your Gmail | `uplink-archive` |
| 4–10 s | The copy climbing | moves | `uplink-copying` |
| 10–16 s | Services tied to the old address, ticked one by one | with every account | `uplink-checklist` |
| 16–21 s | Downlink: a request letter, then its deadline | Ask what they hold | `downlink-letter`, `downlink-deadline` |
| 21–24 s | The name and freeorbit.org | Take your digital life back | |

## The explainer

One to two minutes of real screens with on-screen text and hand-written captions, no voice (D-APP-121). Chapters match the scenes. A voice can be added later over the same script.

| Time | Scene | From |
| --- | --- | --- |
| 0–6 s | Hook: years of email, hundreds of accounts, one company | |
| 6–18 s | The problem: leaving is hard | |
| 18–26 s | What Freeorbit is: free, on your computer, one service at a time | `first-run`, `catalog` |
| 26–60 s | Uplink: the archive, a new provider, the copy, the check, the checklist | `uplink-archive`, `uplink-provider`, `uplink-copying`, `uplink-check`, `uplink-checklist` |
| 60–85 s | Downlink: pick companies, write the request, track the deadline | `downlink-companies`, `downlink-letter`, `downlink-deadline` |
| 85–100 s | Privacy: runs on your computer, the assistant optional, no tracking, GPL | `first-run` |
| 100–110 s | Where to get it: freeorbit.org, Linux and Windows, the source | |

## The README

The order from [launch-prep.md](../research/launch-prep.md#readme): the headline, `catalog` as the hero until CH-51's loop is uploaded to replace it, Download, why it exists with the privacy promise, what it does with `uplink-move` and `downlink-request` in light and dark, Support development, Contributing, Licence, Trademarks.
