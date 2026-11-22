# Brand

What Freeorbit is called, what its icon is, and how it speaks, for anyone drawing a screen, writing its words, or making a page about it. It gathers what is already decided, and lists what is not.

How screens are laid out is in [the design system](design-system.md), and the default look's colors and type in [the Breeze look](looks/breeze.md).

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

## The icon

A person in orbit above Earth, pointing at a galaxy, in Breeze's colorful style (D-DS-024).

| File | What it is | Used |
| --- | --- | --- |
| `apps/desktop/src-tauri/icons/icon.svg` | The full icon, on a 48 by 48 grid | At 32px and larger: the window, the installer, the app's own screens |
| `icon-small.svg`, beside it | The helmet, close up | At 16, 20, and 24px, where the full icon is unclear |

- **One source.** `pnpm design:app-icon` makes every other file from these two. Never edit a generated one.
- **Colors.** Breeze's own blue, `#3daee9`, and yellow, `#fdbc4b`, on its light greys. They do not follow the user's accent or theme.
- **In the app.** `AppLogo` draws it at 22px beside the name in the sidebar, and at 24px on the screens with no shell, such as first run.
- **Beside the name**, the icon comes first, `--space-2` away, with the name in `--font-size-heading`, strong.

## Color and type

The brand has no palette of its own apart from the icon. A screen takes its colors from the look and theme, and its accent from the user.

- **Default.** Breeze, dark, with the blue accent, is what a new install and every frame shows.
- **Typeface.** Noto Sans, bundled, in weights 400 and 600.

## Voice

How the app's words sound. The layout rules for words are in [the design system](design-system.md#how-a-screen-is-organized).

- **Everyday words.** Say "your email", not IMAP or mbox. A technical word appears only on an option marked Advanced.
- **Say what happens.** A destructive screen writes its consequence. A disabled action says what it needs, such as "Needs the new account".
- **Recommend, do not push.** Mark one action as suggested, and leave the others on screen.
- **Sentence case** everywhere, buttons and titles included.
- **One word for one thing.** A button with the same job has the same words on every screen.
- **Nothing leaves the computer unsaid.** Where an action sends something out, the screen says what and to whom.

## Accessibility

Part of the brand, not an extra: the app is for everyday people on their own computers. The rules are in the design system, under [Color](design-system.md#contrast), [Space and size](design-system.md#space-and-size), and [Keyboard and screen readers](design-system.md#keyboard-and-screen-readers).

## Not decided yet

Each of these needs the designer or the owner before anyone relies on it.

| What | Why it matters |
| --- | --- |
| Clear space around the icon, and its smallest size outside the app | A web page or a store listing has no rule to follow |
| The icon on a dark or colored background | Its light greys were drawn for a light tile |
| A wordmark: the name drawn as a logo, with or without the icon | The name is set in the UI font today |
| What must never be done to the icon | No list of misuse exists |
| An icon for each plugin | Uplink and Downlink use a line icon from the look's set |
| A word list: the one word for each thing, and words to avoid | "One word for one thing" has no list to check against |
| A tagline | The idea above is a description, not a line to print |
