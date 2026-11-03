# Naming and branding research

Research for the final app name, the plugin names, and the branding, done 2026-11-03 from [the vision](../app/vision.md). Nothing here is decided. A choice goes to [decisions.md](../log/decisions.md) when Ken makes it. Collision and domain checks are a snapshot from that day. Recheck the shortlist before it is final.

## How naming works

A name is a promise in one word. For this app it has to say "this is yours again" to someone who is not technical, and still sound right to a privacy-minded Linux user.

### The strength scale

Trademark law and naming practice both sort names on one scale, from weakest to strongest:

| Kind | Example | Trade-off |
| --- | --- | --- |
| Generic | "Email Mover" | Says what it is. Cannot be owned, and cannot be found in a search. |
| Descriptive | "Leave Gmail" | Clear at once. Weak as a brand, fine as a plugin name. |
| Suggestive | "Freehold", "Waymark" | Hints at the idea through a metaphor. The usual sweet spot for an app. |
| Arbitrary | "Apple" for computers | A real word with no link to the product. Strong, but says nothing. |
| Coined | "Ownstead" | An invented word. Easiest to own and to search, hardest to remember at first. |

For a small open-source app, suggestive or a light coinage usually works best. A name that tells the story saves the money a big company would spend teaching people what "Apple" means.

### Checklist for a good name

- **Says the aim, not the enemy.** It should still fit when the tenth plugin has nothing to do with Google.
- **Easy to say and spell after hearing it once.** Someone will recommend it out loud.
- **Searchable.** A search for the name plus "app" should be able to find it.
- **No collision in software.** Especially not in privacy, Linux, or self-hosting, where the users are.
- **Works as an identifier.** The binary, the data folder, `app.<name>.desktop`, the GitHub org, and the package names.
- **No bad meaning in other common languages.**
- **Calm.** The users are anxious about a big move. Words like "escape", "exodus", or "breakout" feel dramatic and adversarial.

### What open source changes

- Money is not the goal, but the name still has to be findable, trusted, and not confused with a company product.
- A trademark registration is optional. Many projects (Thunderbird, Immich, Jellyfin) only defend the name later, often through a foundation. A name nobody else uses in software is enough to start.
- Avoid a name a company already holds for software. A renamed fork or a cease-and-desist letter costs more than choosing carefully now.
- A forked project needs to be able to tell itself apart, so the brand should sit in the name, not in the code.

## Why "Dealphabet" should change

- **It names the enemy.** The vision is about the user's control, not about Google. The tenth plugin may have nothing to do with Alphabet.
- **It uses a trademark.** Alphabet is Google's parent company. Google's guidance asks developers not to use its names, or names confusingly similar, in a product, company, or domain name.
- **The "de-" shape is a cleanup word.** It describes what the user loses, not what they gain.
- It took real thought to understand. The everyday user in [personas](../app/personas.md) may not know what Alphabet is.

The same applies to the plugin name "De-Google Gmail". Google's Workspace guidance gives one allowed pattern: the trademark after "for" or "compatible with", with a ™ and a line saying it is a Google trademark, as in "for Gmail™". So "Leave Gmail" is risky as a product name, while "Email move, for Gmail™" follows the documented pattern. A plugin inside an app is a lighter case than an app in a store, but following the documented pattern removes the question.

## What the name has to carry

From the vision and the personas:

- Ownership and control: the user's life, data, and information.
- A journey that takes days or weeks, can be paused, and remembers where you are.
- Local, on your own machine.
- Calm and guiding, not dramatic. The app recommends, the user decides.
- Room for many plugins, not only email and not only Google.

## Directions

Each direction is a metaphor the whole brand can grow from: the icon, the words on screens, and the plugin names.

### A. Owning it outright (land and home)

The idea: today you rent your digital life from a landlord. This app helps you own it.

| Name | Meaning | For | Against |
| --- | --- | --- | --- |
| **Freehold** | Land you own outright, with no landlord. The opposite of leasehold. | A real, calm, grown-up word. Exactly the vision's aim. Little software use: a small personal web server project from years ago. | Common in property and law, so search results are crowded. Every short domain is taken or parked. Less known outside UK and Commonwealth English. |
| **Ownstead** | Coined: own plus homestead. A place you build and keep for yourself. | Distinctive and searchable. No app or project found under the name. `ownstead.org` had no DNS records, which suggests it may be free. | A made-up word needs one explanation. Could be misheard as "homestead". |
| **Unrent** | Coined verb: stop renting. | Short, a clear story ("unrent your digital life"). No app found. `unrent.org` had no DNS records. | A "un-" word, so a little of the same "defined by what you leave" problem. Sounds like a property app. |

### B. Finding the way (trails and markers)

The idea: a long journey through unfamiliar ground, with markers that show the way and where you stopped.

| Name | Meaning | For | Against |
| --- | --- | --- | --- |
| **Waymark** | A sign that marks a trail. | Fits the guided, phase-by-phase journey and the checklist. Friendly. | Crowded: several apps on the App Store, a map plugin, a roadmap tool. Hard to own. |
| **Cairn** | A stack of stones that marks a path, added to by everyone who passes. | A lovely open-source metaphor: each traveler adds a stone. | Very crowded: over 2,000 GitHub repos, one with almost 5,000 stars. |

### C. Holding on (keeping what is yours)

| Name | Meaning | For | Against |
| --- | --- | --- | --- |
| **Holdfast** | Something that holds tight; "hold fast" means keep a firm grip. | Strong, positive. | A video game and other software already use it. Can sound defensive. |
| **Homeward** | Going home. | Warm, clear, easy to say. | A common word, many companies, every domain taken. |

### D. Plain and descriptive

A name that just says the job, such as "Own Your Data" or "Take Back". It is the clearest option for the everyday user, but it cannot be found in a search or protected, and many privacy guides and campaigns use the same phrases.

### Single words and domains

Every short real word checked had its `.com`, `.org`, and `.app` taken, and many are parked for sale. That is normal in 2026, and the name should not be chosen for its domain. The usual open-source answers:

- A project subdomain or path on a domain Ken already owns. The update host already waits on a domain (chunk 19e in [build-order.md](../log/build-order.md)).
- A longer form, such as `<name>app.org` or `get<name>.org`.
- A coined name, which is the one way to get a short domain.

## Plugin names

There are two common ways to name a family of products:

| Way | Example | Fit |
| --- | --- | --- |
| **One brand, plain plugin names** | "Freehold" with plugins "Email move", "Photos move", "Data requests" | The usual choice for one app with many tools. The app carries the brand, and each plugin says its job in plain words. The everyday user reads what a plugin does from its name. |
| **A name for every plugin** | "Freehold" with plugins "Courier", "Lantern" | Charming, but each name has to be learned, and the catalog stops explaining itself. |

Ken chose a name for every plugin (see [Shortlist](#shortlist)). The research recommendation had been one brand with plain plugin names, named for what the user gains, and the company name after "for" with a ™ where one is needed. The built-in plugin then reflects the brand through the shared metaphor, icon, and words on its screens, not through a second brand name. Examples, in direction A:

- App: Freehold. Built-in plugin: "Move your email", with "for Gmail™" under the title.
- On screens: "Your Freehold" for the overview, "what you hold" for what is moved.

The plugin id `degoogle-gmail` should change with the name, since ids are hard to change after a public release.

## Shortlist

On 2026-11-03 Ken chose direction A (owning it), a light coinage, and a name for each plugin. These are coinages in that direction. "Not registered" means `whois` found no `.org` registration that day. "No GitHub account" means the name was free as a GitHub user or org.

| Name | Meaning | `.org` | GitHub | Notes |
| --- | --- | --- | --- | --- |
| **Ownstead** | Own plus homestead: a place you build and keep. | Not registered | Taken by an account | One repo uses it. No app found. The strongest story. |
| **Ownhold** | Own plus freehold or household: what you hold as yours. | Not registered, and `.app` has no DNS | No GitHub account | No repos at all. Short and plain. Says "own" twice in a way. |
| **Ownfold** | Own plus fold, the old word for a safe pen for a flock. | Not registered | No GitHub account | Gentle, unusual. "Fold" also means giving up, in cards. |
| **Selfstead** | Self plus homestead. | No DNS, and `.app` has no DNS | Taken by an account | Close to self-hosting, which the power user knows. |
| **Yourstead** | Your plus homestead. | No DNS, and `.app` has no DNS | No GitHub account | Warm and direct, longer to say. |
| **Unrent** | Stop renting your digital life. | No DNS | Taken by an account | Strong story, but a "un-" word and sounds like property. |

A `.com` was taken for every one, and that does not matter for an open-source project.

### Plugin names

Each plugin gets its own name. A shared metaphor keeps the names a family, so a new user learns one idea, not a list. A plain line under each name still says the job, for the everyday user and so a company name appears only after "for".

In the homestead metaphor, each plugin is a part of the house:

| Plugin | Name idea | Why | Line under it |
| --- | --- | --- | --- |
| Gmail (built-in) | **Porch** | Where your mail arrives. | Move your email, for Gmail™ |
| Data requests | **Deed** | The paper that proves what is yours. | Ask companies what they hold about you |
| Photos move | **Loft** | Where the keepsakes are stored. | Move your photos, for Google Photos™ |
| Data broker opt-outs | **Fence** | It keeps strangers out of your yard. | Remove your details from data brokers |
| Passwords | **Latch** | It locks the door. | Move your passwords to a manager you choose |

Common words are fine inside the app, since the app name carries the brand. A few are company names elsewhere (Porch and Latch are US companies), so the plugin name is always shown with the app or its line.

## What a rename touches

363 files mention "Dealphabet" today. The ones that matter most are `productName` and `identifier` (`app.dealphabet.desktop`) in `apps/desktop/src-tauri/tauri.conf.json`. The identifier names the data folder and the updater target, so it must be final before the first public release, as noted under "The rename before a public release" in [build-order.md](../log/build-order.md).

## Sources

- [Google APIs branding guidance: don't use our names in your name](https://about.google/brand-resource-center/guidance/apis/)
- [Google Workspace Marketplace branding guidelines](https://developers.google.com/workspace/marketplace/terms/branding)
- [Freehold personal web server on Open Hub](https://openhub.net/p/freehold)
- [Waymark on AlternativeTo](https://alternativeto.net/software/waymark/about)
- GitHub repository search and `dig` DNS lookups for each name, run 2026-11-03.
