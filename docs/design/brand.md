# Brand

What Freeorbit is called, what its icon is, and how it speaks, for anyone drawing a screen, writing its words, or making a page about it. A brand question it does not answer goes to the owner, as a row in [gaps.md](gaps.md), before anyone relies on a guess.

How screens are laid out is in [the design system](design-system.md), and the default look's colors and type in [the Freeorbit look](looks/freeorbit.md).

## The idea

Freeorbit helps a person move their digital life off the big platforms, on their own computer, at their own pace.

- **The name.** Out of any giant's pull, on a course you set. Nobody owns space, so a life there is nobody's territory, and the app is the journey to get it there.
- **What it carries.** Ownership and control, a journey of days or weeks that can be paused, and everything kept on the user's own machine.
- **Its manner.** Calm and guiding, not dramatic. The app recommends, and the user decides.

The reasoning and the names that were not chosen are in [the naming research](../research/naming.md).

## Names

- **Freeorbit** is one word with one capital. Not "FreeOrbit", "Free Orbit", or "freeorbit" in a sentence.
- **Plugins are a family.** Each is a part of the voyage: Uplink moves your email, and Downlink asks companies what they hold about you.
- **A plain line under each plugin's name says its job**, in everyday words, so nobody has to learn the metaphor.
- **Another company's name** appears only after "for", with its mark, as in "for Gmail™".
- **The line under the name**, on a web page or a store listing, is "Your digital life, on your own course." (D-DS-076).
- **A plugin's icon** is a line icon from the look's set, named by concept, so it follows the look and theme. A plugin ships no artwork (D-DS-075).

## The icon

A person in orbit above Earth, pointing at a galaxy, in Breeze's colorful style (D-DS-024).

| File | What it is | Used |
| --- | --- | --- |
| `apps/desktop/src-tauri/icons/icon.svg` | The full icon, on a 48 by 48 grid | At 32px and larger: the window, the installer, the app's own screens |
| `icon-small.svg`, beside it | The helmet, close up | At 16, 20, and 24px, where the full icon is unclear |

- **One source.** `pnpm design:app-icon` makes every other file from these two. Never edit a generated one.
- **Colors.** Breeze's own blue, `#3daee9`, and yellow, `#fdbc4b`, on its light greys. They do not follow the user's accent or theme.
- **In the app.** `AppLogo` draws it at 22px beside the name in the sidebar, and at 24px on the screens with no shell, such as first run.
- **Beside the name in the app**, the icon comes first, `--space-2` away, with the name in `--font-size-heading`, strong.

### Outside the app

How the icon and the name are used on a web page, a store listing, or a document (D-DS-072 to D-DS-074).

| Rule | Value |
| --- | --- |
| The name beside the icon | Noto Sans, weight 600, in the page's text color. No drawn wordmark. |
| The gap between them | A third of the icon's width |
| The name's type size | 0.6 of the icon's height, such as 28px beside a 48px icon |
| Clear space | Nothing within half the icon's width, on every side |
| Smallest size | 16px. Under 32px use the helmet, `icon-small.svg` |
| Background | Any plain color, light or dark, with the icon unchanged. Never a photo or a pattern. |

### Never

What is never done to the icon and the name (D-DS-077).

- Never recolor, stretch, rotate, or crop the icon.
- Never add a shadow, a glow, or an outline.
- Never put it on a photo or a pattern.
- Never set the name in another typeface, or split it into two words.
- Never use the helmet above 24px.

## Color and type

The brand's own palette is [the Freeorbit look](looks/freeorbit.md), Nebula (D-DS-200): a blue-black night sky with an amber accent, beside the icon's own colours. The app and freeorbit.org draw Deep orbit until the chunk that builds it. In the app, a screen takes its colors from the look and theme, and its accent from the user.

- **Default.** Freeorbit, dark, with the amber accent (D-DS-203), is what a new install, every frame, the site, the video, and every shot show (D-DS-164). Breeze is the other built-in look.
- **Typeface.** Noto Sans, bundled, in weights 400 and 600.

## Voice

How the app's words sound. The layout rules for words are in [the design system](design-system.md#how-a-screen-is-organized).

- **Everyday words.** Say "your email", not IMAP or mbox. A technical word appears only on an option marked Advanced.
- **Say what happens.** A destructive screen writes its consequence. A disabled action says what it needs, such as "Needs the new account".
- **Recommend, do not push.** Mark one action as suggested, and leave the others on screen.
- **Sentence case** everywhere, buttons and titles included.
- **One word for one thing.** A button with the same job has the same words on every screen. The words are in [the list below](#the-word-list).
- **Nothing leaves the computer unsaid.** Where an action sends something out, the screen says what and to whom.

## The word list

The one word the app's screens use for each thing (D-DS-078). A new thing gets its row here before a screen names it.

| Thing | Say | Not |
| --- | --- | --- |
| The helper that explains and drafts | assistant | AI, bot, copilot |
| The main job | move | migrate, transfer, switch |
| A company you have a login with | service | account, site, app |
| The email account itself | account | service |
| Who hosts the email | provider | host, mail server, email company |
| A part you install | plugin | extension, add-on, module |
| Steps for one service | guide | tutorial, instructions, how-to |
| The list of services to change | checklist | to-do list, task list |
| Where files are | folder | directory, path |
| Entering a service | sign in | log in, login, log on |
| Erasing data | delete | remove, clear, wipe |
| Taking a row off a list, with nothing erased | remove | delete |

## Accessibility

Part of the brand, not an extra: the app is for everyday people on their own computers. The rules are in the design system, under [Color](design-system.md#contrast), [Space and size](design-system.md#space-and-size), and [Keyboard and screen readers](design-system.md#keyboard-and-screen-readers).
