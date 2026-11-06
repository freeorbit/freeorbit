# Uplink test data: Retire Gmail

Flows: Retire Gmail. Shared rules and personas are in [core.md](core.md).

## Rules

- "Still to do" counts only the To do status, including services added by name. Accepted 2026-10-30. (GM-23; 2026-10-30)
- The `retire-none-to-do` fixture is exempt from the rule that a seeded checklist state has every status. Accepted 2026-10-30. (GM-23; 2026-10-30)

## Datasets

### D15. Retire

Covers: GM-22, GM-23.

Starts from: `gmail-retire-ready`, `gmail-finished-dormant`, `gmail-finished-deleted`.

**What it holds.** No new mail data. The journey states `gmail-retire-ready`, `gmail-finished-dormant`, and `gmail-finished-deleted` are built on D01 `small` and D10.

**A passing run shows:**

- The Takeout walk-through lists what is not backed up.
- Skipping the backup needs the stated confirmation.
- Delete shows the Google account warning: Drive, Photos, purchases, and Android sign-in stay, and the plugin does not remove them. Delete needs a confirmation with that consequence on screen.
- Stopping at the confirmation leaves the user dormant.
- Both choices can finish the journey.
- No call is made that deletes anything at Google.
- Before the choice, the step shows the manifest's To do count for the D10 state, and a link that opens Accounts.
- Continuing to Google's delete page sends one Google address to the link stub. The journey is then finished, and the step says the deletion was started on Google.
- The step's help says what dormant keeps and what delete keeps, and that nothing is deleted until the user confirms. Checks find these, not the wording.
- With AI off from the start, the step finishes.

## Edge-case fixtures

| Fixture | What is wrong or unusual | Covers | Reach |
| --- | --- | --- | --- |
| `retire-none-to-do` | Every row is done, skipped, delete, or unsubscribe. The count says none are left, and both choices stay available. | GM-23 | stored in `gmail-retire-ready`, the none-to-do variant |
| `retire-added-name-to-do` | The only To do row is a service added by name. The count is 1. | GM-23 | stored in `gmail-retire-ready`, the added-name variant |

## Journey states

| State | What is already done |
| --- | --- |
| `gmail-retire-ready` | Monitor is left. The user is on the Takeout backup step. One variant has no row to do, as in `retire-none-to-do`. One has only `Lumen Ferry`, added by name, to do, as in `retire-added-name-to-do`. |

## Gaps

- **What counts as still to do.** Resolved 2026-10-30. Only the To do status, including services added by name.
- **Delete confirmed, page not continued.** In the frames, Continue to Google is the confirmation, so there is no confirmed-but-not-continued state. The plugin cannot know whether Google finished the deletion, and data does not assert that.
