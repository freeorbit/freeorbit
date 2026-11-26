# Colors for the row icons

How the icons that mark a list row could take color, in the KDE Breeze way, researched 2026-11-26 for chunk CH-43. The marks are a row's guide, its suggested task, and where its category came from, from the icon pilot on the importance frames. Ken chose option A, with a tooltip on every icon (D-DS-153); the colors are in [the Breeze look](../design/looks/breeze.md#colors-of-the-row-icons).

## What KDE does

Breeze draws small icons in one color, and uses color only for what a state means.

- **Monochrome at small sizes.** Breeze's monochrome style is for 16 and 22px icons, and relies on shape over color ([monochrome icons](https://develop.kde.org/hig/icons/monochrome/)).
- **Color by meaning.** The HIG gives each color a kind of action or state.

| Color | Breeze's meaning | Stock value |
| --- | --- | --- |
| Text | Non-destructive actions and states: navigation, acceptance | `#eff0f1` dark, `#232629` light |
| Green | Success: completion, connection, security | `#27ae60` |
| Orange | Warning: unsure, needs the user | `#f67400` |
| Red | Destructive: delete, remove, error | `#da4453` |
| Blue | Manipulation: selection, insertion, focus | `#3daee9` |

- **The icon follows the color scheme.** A Breeze icon names a role, such as `ColorScheme-PositiveText`, never a fixed color, so it follows the user's scheme ([icon workflow tips](https://community.kde.org/Guidelines_and_HOWTOs/Icon_Workflow_Tips)).
- **Blue vanishes on a selection.** KDE found that icons drawn in the highlight color disappear on a selected row ([T10046](https://phabricator.kde.org/T10046)).
- **Emblems.** A status emblem sits in an icon's bottom-right corner, at least 5px, with 1px clear around it. Lucide's book icons, such as `book-check` and `book-alert`, already work this way.

## What our look adds

Our Breeze look keeps KDE's meanings with its own desaturated values ([breeze.md](../design/looks/breeze.md)).

- **Rules.** An icon takes its text's color or its status color, never the accent unless it is the accent action. The danger color is only for delete and failure. Color is never the only signal.
- **Our status colors map to KDE's roles.** Done is green, Waiting on you is orange, Failed is red, and the accent is blue. In progress is violet, which KDE has no role for.

## Measured contrast

An icon needs 3:1 against what it sits on (WCAG 2.2, 1.4.11). Measured on the card, and on a selected row's tinted fill.

| Color | Dark card | Light card | Selected, dark | Selected, light |
| --- | --- | --- | --- | --- |
| Stock green `#27ae60` | 5.8 | 2.9 | | |
| Stock orange `#f67400` | 5.8 | 2.8 | | |
| Stock red `#da4453` | 3.9 | 4.3 | | |
| Stock blue `#3daee9` | 6.6 | 2.5 | | |
| Our Done | 8.5 | 5.7 | 6.1 | 4.6 |
| Our Waiting on you | 8.9 | 5.7 | 6.3 | 4.6 |
| Our Failed | 6.4 | 5.4 | 4.6 | 4.3 |
| Our muted text | 6.0 | 5.6 | 4.3 | 4.5 |

- **Stock Breeze colors fail on light.** Green, orange, and blue fall under 3:1 on a white card.
- **Our tokens pass everywhere.** Each is at least 4.3:1, on a selected row too.

## Options

Each option colors the same marks with tokens the theme already has, so an accent or theme change follows.

| Mark | A. Breeze meaning | B. Quiet | C. Stock KDE colors | D. A hue per kind |
| --- | --- | --- | --- | --- |
| Our guide | Done green | Muted | `#27ae60` | Green |
| Your own guide | Text | Muted | Text | Green |
| Found, not checked | Waiting orange | Waiting orange | `#f67400` | Green |
| Flagged as wrong | Waiting orange | Waiting orange | `#da4453` | Green |
| No guide yet | Muted | Muted | Muted | Green, faint |
| From our list | Done green | Muted | `#27ae60` | Blue |
| From your mail | Muted | Muted | Text | Blue |
| Suggested by the assistant | Waiting orange | Waiting orange | `#f67400` | Blue |
| Set by you | Text | Muted | Text | Blue |
| Change email, Unsubscribe | Text | Muted | Text | Violet |
| Delete account | Failed red | Failed red | `#da4453` | Violet |

- **A. Breeze meaning.** KDE's rule with our tokens: green for what is checked, orange for what waits on you, red only for delete, and quiet otherwise. A row reads at a glance: green is safe, orange needs a look.
- **B. Quiet.** Only what needs you takes color: orange to check, red to delete. The calmest list; most rows stay grey.
- **C. Stock KDE colors.** Plasma's exact values. They fail 3:1 on the light theme, and the saturated colors vibrate on dark, which the look avoids; fixing both leads back to A.
- **D. A hue per kind.** Each family of marks gets one hue. It tells guide from source, but color then means a family, not a state; blue is the selection, and violet is In progress.

## Recommendation

Option A, with B as the fallback if A feels busy on a long list.

- **It is Breeze's own rule.** Color follows meaning, from roles the theme already defines.
- **Orange means the same thing everywhere.** A found guide and the assistant's category both wait for your check.
- **It passes contrast** on both themes and on a selection, with no new color.
