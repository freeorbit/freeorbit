# The website

freeorbit.org: its pages, how it is built, and how it reaches the site repo (CH-50). What it says and shows is in [launch-direction.md](launch-direction.md), and its look in [the Freeorbit look](../design/looks/freeorbit.md).

## Where it lives

| Part | Where |
| --- | --- |
| Source | `site/` in this repo, an Astro project in the pnpm workspace (D-APP-122) |
| Pictures and clips | `media/`, shot by `pnpm media:capture`; the site imports them, and Astro resizes the shots to WebP |
| Served from | The public repo `freeorbit/freeorbit.github.io`, by GitHub Pages, at freeorbit.org with HTTPS enforced |
| Kept in the site repo | `CNAME`, `.nojekyll`, `README.md`, and `app/latest.json`, the app's update feed that [publish.yml](../../.github/workflows/publish.yml) writes |

## Pages

| Page | Holds |
| --- | --- |
| `/` | The landing page: D-APP-119's sections with D-APP-123's; the hero loop at the top and the explainer under the privacy promise (D-APP-137) |
| `/download/` | Linux and Windows, each with its steps and its installer, and macOS later |
| `/privacy/` | What the app and the site keep and send, and Security |
| `/why/` | The problem, what Freeorbit does, its promises, and the name |
| `/contribute/` | Bugs, code, open data, translation, plugins, and conduct |
| `/uplink/` | Its four parts, the checklist's order, Tell your contacts, guides with Claude, the providers table, what it uses, and what it cannot do (D-APP-134) |
| `/downlink/` | Its four steps, the hand-over from Uplink, where it works, the legal-reading note, and what it keeps |
| `/assistant/` | Off at first; four ways to run it side by side, what it does in each plugin, Claude's cap and spend, and tool servers |
| `/docs/` | Seven user docs in Markdown, from getting started to troubleshooting, with a side menu (D-APP-135) |
| `/tour/` | The explainer, then a move in thirteen real screens, one at a time, with Back, Next, and the arrow keys |
| `/roadmap/` | Done, Now, Next, Later, and Ideas, read from [roadmap.md](roadmap.md) (D-APP-136) |
| `/press/` | Words to quote, facts, the logo, and every screenshot to download |
| `/404.html` | Lost in space |

Also served: `/sitemap.xml`, written from the pages at build, `robots.txt`, and `/.well-known/security.txt`, which expires a year on and is renewed before then.

The landing page has a Make it yours section for the looks, the title bar, reduce motion, and the sidebar. The docs are plain Markdown pages for now; they move to Starlight when translations or many pages arrive (D-APP-135).

## Rules

- **Nothing from a third party.** Fonts, pictures, clips, and scripts come from the site itself. No trackers, no analytics, no cookies, no embeds. Each page carries a content security policy that Astro writes, so no element may have an inline `style` attribute: use a class.
- **Every link out** is in `site/src/links.ts`.
- **What the app is, from the app** (D-APP-132). Plugin names and summaries, Uplink's providers, and the Coming later ideas come from `site/src/appData.ts`, which reads the manifests, `providers.toml`, and the catalog's `later.ts` at build. A page that names a provider or an idea by hand fails `site/src/appFacts.test.ts`.
- **Until launch** (D-APP-133). The download button says the app is a release candidate; remove the line at CH-53.
- **Real screens only.** A picture is a `media/` file named in `media/shots.json`, through `Shot` or `Clip`. A missing one fails the build.
- **Motion** is calm, and none at all with reduced motion: a clip shows its poster or first frame, and nothing rises or turns.
- **The download button** names the visitor's system and takes the installer's address from the site's own `/app/latest.json`, only when it is on the project's GitHub releases. With no feed, it opens the latest release's page.
- **The theme** follows the system until the visitor picks one, which `public/theme.js` keeps in their browser. The hero is always the night sky.
- **Astro's telemetry is off** in every script, so a build reports nothing.

## Build, look, and publish

```bash
pnpm --filter @freeorbit/site build
```

```bash
pnpm --filter @freeorbit/site preview
```

- The build writes `site/dist/`. `pnpm -r build`, part of `pnpm check`, builds it too.
- Preview the built site, not `astro dev`: the content security policy is only written by a build.
- A merge to `main` that changes `site/`, `media/`, or the icon runs [site.yml](../../.github/workflows/site.yml). It builds the site and runs `tools/site/sync.mjs`, which replaces the site repo's files with the build and keeps the ones above, then pushes with the deploy key.
- Pages takes a minute or two to serve a push, and caches each file for up to 10 minutes.
