# app decisions, closed

Decisions in app that a later one replaced, with what replaced them. Cite one by its ID.

| ID | Date | Decision | Why | Status |
| --- | --- | --- | --- | --- |
| D-APP-139 | 2026-11-29 | The videos' words, low and centred on a frosted box at half opacity with a blue glow, rise as they fade in; the explainer's captions use that look. | Ken, CH-51 caption styles: no background felt too faint, so a soft box that still shows the screen. | superseded by D-APP-142 |
| D-APP-121 | 2026-11-28 | How does the 1 to 2 minute explainer speak? On-screen text and captions, no voice | Nothing to re-record when a screen changes; captions written by hand, which few apps have. | superseded by D-APP-141 |
| D-APP-109 | 2026-11-28 | security@ and hello@freeorbit.org forward through ImprovMX's free plan. | SECURITY.md needs a contact; forwarding costs nothing, and replies come from Ken's own address. | superseded by D-APP-115 |
| D-APP-103 | 2026-11-28 | Ken applies to NLnet's Restack fund in its next round. | A first grant is €5,000 to €50,000, and Restack covers privacy-friendly alternatives to closed services, which Uplink and Downlink are. | superseded by D-APP-151 |
| D-APP-020 | 2026-11-05 | Fixes from the second E2E run (E2E-006 to 016): dated marks, a second proof request, the header's to-follow-up count, https form addresses, quoted email local parts, 200-character names. | The stories asked for them, and the header and history line said the wrong thing. | moved to D-DR-009 |
| D-APP-018 | 2026-11-04 | The Windows SDK and CRT keep pinned versions but drop the tree hash and link check (SEC-044), trusting xwin's manifest check as an accepted risk. | The tree hash took four extra runs to stabilise, needs a test build at each SDK bump, and guards only the Actions cache. | moved to D-ST-085 |
| D-APP-017 | 2026-11-03 | The data-requests plugin is Downlink, id downlink, story prefix DR-, with the line Ask companies what they hold about you, and an overview of every request. | Ken chose it: the user's data coming back down from orbit, paired with Uplink, and no privacy product used it. | moved to D-DR-010 |
| D-APP-016 | 2026-11-03 | Downlink's first pass covers GDPR and UK GDPR: it writes each letter for the user to send, then reminders and complaints, for companies from Uplink, a catalog, or the user. | From the data-requests research; the full scope is in Downlink's overview and stories. | moved to D-DR-011 |
| D-APP-015 | 2026-11-03 | The build fetches AppRun, linuxdeploy, and the AppImage plugin itself, each checked against a SHA-256 in tools/release/build-tools.txt (SEC-042), so the bundler downloads none. | A cache hit or an upstream change could otherwise carry unchecked files into a signed setup. | moved to D-ST-086 |
| D-APP-014 | 2026-11-03 | The Gmail plugin is Uplink, id uplink, with the line Move your email, for Gmail™; its story prefix stays GM-. | Ken chose it: a signal up to orbit, unused by any email product, and Google allows its mark only after for. | moved to D-GM-061 |
