# Workflow kit: project kinds and test-data changes

Suggestions for the freeorbit-workflow kit, from running it on Freeorbit and from Atlas NX's critical-risk work. Not a decision: each goes to the kit's owner, and is piloted on one project before it reaches the kit. Written 2026-11-13.

## What works and what does not

- **Works.** The four steps, asking at the fork, frames before code, and the blind test-data designer finding gaps in stories. In one Freeorbit refresh it caught two real design faults before any code.
- **Does not scale.** The test-data spec is written as prose at one level of detail. Rules, datasets, fixtures, states, and gaps all grow with every story. Freeorbit's Uplink spec is about 200 KB in 14 files, and one feature added 23 fixtures and 18 rules to review. The value is in the gaps; the cost is in the volume.
- **Assumes the stories hold the rules.** True for an app like Uplink. Not for a domain product like Atlas NX, where the rules come from documents and an outside expert.

## Project kinds

The kit treats every project the same. A project could name its kind in `.workflow/config.json`, and the kind sets which steps and test-data layers apply.

| Kind | Example | Where the rules come from | What the test data needs |
| --- | --- | --- | --- |
| App | Freeorbit's Uplink | Stories and flows | Story check, invariants, a small variations table |
| Domain product | Atlas NX | A domain expert and source documents, as well as stories | Step 0 source analysis, a domain register owned outside the repo, packs per risk or industry, an accuracy set |
| Data pipeline | An import or reporting job | Input contracts and outputs | Contracts per source, golden files, property tests |
| Integration | A sync with another system | The other system's API and its limits | A stand-in for the other system, recorded replies, failure modes |
| Content or catalog | Uplink's service guides | Public sources and a reviewer | Source checks, freshness, review state |

A project can be more than one kind by area: Atlas NX's sign-in area is an app; its control review is a domain product.

## Test-data changes

### 1. Split the designer's job in three

| Job | Output | When |
| --- | --- | --- |
| Story check | Gaps and contradictions, as questions for the story's owner | Whenever stories change, cheaply |
| Invariants | New or changed register entries | At chunk start |
| Variations | New rows in a variations table | At chunk start, high-risk stories only |

Today all three come back together as prose, so a reviewer cannot answer the gaps without wading through the rest.

### 2. Invariants in a categorised register

One register per area plus a shared one, each entry an ID, a category, a one-line rule, and the stories it covers. The kit ships the category list, and a project can add its own:

- Never sent or stored
- Money and limits
- Time
- Input shape
- State and transitions
- Trust and outside text
- Evidence and citations (domain products)
- Workspaces and tenancy (multi-client products)

A new story mostly adds its ID to existing entries. The reviewer accepts a category's entries together.

### 3. Variations as tables, built by code

A fixture becomes a row: the axes it sets, the expected result, and the rule IDs it checks. The generator expands the table, pairwise where the full product is too large. Prose stays only for a journey, which describes a person walking through screens.

### 4. Tier stories by risk

Each story gets a risk tag: high for money, privacy, irreversible steps, outside input, evidence, or tenancy. A low-risk story gets one journey and its invariants. Only a high-risk story gets variations. The kit's `wf testdata` reports the tier with each stale story.

### 5. Limits that warn

`wf doc:check` warns when an area's spec passes a size, or a refresh adds more than a set number of fixtures, so the volume is a choice, not a drift.

## Domain-product additions

- **Step 0, source analysis.** Before Step 1 for an area whose rules come from sources: scripts profile the sample files, write a contract per source type, and only then does a model propose candidate rules, each with its evidence. Samples stay outside the repo.
- **Registers owned outside the repo.** A register whose owner never sees the repo is published as a page they can review and answer, and their answers come back as data. The repo stays the source.
- **Packs.** A pack groups one domain slice (an industry and a critical risk) with its rules, contracts, generator settings, and accuracy set. Stories refer to the configured pack, so they do not grow with every risk.
- **Accuracy sets.** Accepted, redacted real samples with expected answers, measured where they are stored, against a target the owner agreed. Never committed.

## Found in the Freeorbit pilot

Piloted on 2026-11-13: the Guides tab spec became a folder of 15 short files, each one screen, with topic files that hold a topic's checks and edge cases side by side. Rules, gaps, and fixtures are tables by category. Ken found the one-file version still too long to read at a glance.

What the kit needs for it:

- **One row for a folder.** `wf doc:check` wants a `docs/README.md` row for every Markdown file, so a 15-file folder adds 15 rows. It should accept one row for an area folder's README.
- **The designer writes the folder.** Its prompt should return rules, gaps, and fixtures as tables with a category, and a topic file per part of the flow, each held to about one screen (around 30 lines).
- **Formats the tools read.** The designer wrote journey states as a table, and the project's parser read only a list; the pilot's fixture tables moved the stories column. The kit should state these formats once, and its tools should find columns by their header.
- **Ids in arguments.** Freeorbit's test-data tool read only the first story id after the plugin and dropped the rest without an error. Fixed there; any kit command that takes ids should read them all.
- **Superseding a decision.** `wf decision supersede` put moved rows out of order in the closed decisions file, which then failed `doc:check` until sorted by hand.

## How to roll it out

1. Pilot the split, the register, and the tables on Freeorbit's Guides tab spec (DS-DR-22). Done 2026-11-13, above.
2. Use Step 0 and packs on Atlas NX's first critical-risk pack when the samples arrive, from the plan in the Atlas NX repo, `docs/research/critical-risk-test-data-plan.md`.
3. If both cut review time without losing gaps, move them into the kit: the designer agent's prompt, the `design-test-data` skill, `wf testdata`, and the test-data process doc.
4. Measure: the reviewer's time per refresh, the gaps found, and the defects found later that the spec should have caught.
