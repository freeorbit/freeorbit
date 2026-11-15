# Lean test data

How much test data Freeorbit keeps, and why. Decided as D-WF-101 on 2026-11-16, after Atlas NX's D-WF-012. The blind test-data designer reads this on every run, through `testdata.reads`.

## The decision

Test data stays lean. A rule, a fixture, or an acceptance line is kept or added only where it guards against a leak or a loss. The rest is pruned at each review.

## Why

- **The product comes first.** Freeorbit is a set of plugins that will keep growing. The work is building them, not keeping the spec, the generator, and the tests in step with each other.
- **Guards grow until they are the work.** By 2026-11-16 the three areas held 308 rules in about 470 KB, 91 of them cited by no code. The generator had reached about 28k lines and took 15 to 30% of each build chunk.
- **Much of the checking is done by hand.** Ken walks the app against the stories. A spec written for a fully automated system costs more here than it returns.

## The anchor: leak and loss

A guard earns its place only when leaving it out would let one of these through:

- **Leak.** A user's data leaves the machine without being asked: canaries in a request to Claude or a search tool, an export, a log, or the catalog the app ships.
- **Loss.** A user's data is lost or corrupted: a move, a backup, a retire, or an archive read.

Everything else is left to the story's acceptance lines and to checks by hand.

## What it means for each run

- **Propose less.** Propose a rule, a fixture, or an acceptance line only for a leak or a loss. Leave out a guard that only repeats a rule, a story line, or an input class.
- **Prefer what already exists.** Put a new case in an existing dataset or input class before adding a fixture.
- **One dataset per flow area, unless the data itself differs.** A dataset is the seeded data: its seed, records, and counts. A scenario run on the same data is not a new dataset.
  - Its starting point is a journey state, its values are input classes, and what passes is the story's acceptance lines, so it is not written again.
  - Add a second dataset only when the records must be different, such as another mailbox or another volume.
- **Plugins start lean and share.** A plugin cites the app's `core.md` rules for stand-ins, data markers, and shipping by ID, and does not restate them. Its own rules are its leak and loss guards.
- **Code follows the spec down.** When a rule is dropped, the tests that only proved it go, and so does generator support only it used: a profile, a fixture writer, or a scenario. The generator gains a feature only for a test or scenario a chunk needs now.
- **Pruning is normal.** The reviewer drops rows at each review. A dropped rule is never proposed again, and its absence is not a gap to raise. A story check proposes a forgotten acceptance line only for a leak or a loss.

## How it is judged

The next efficiency check compares the generator's share of each chunk, the rule count, and the spec's size with the figures above. It fails if a real leak or loss gets through that a dropped rule would have caught; that rule comes back as a proposed rule.
