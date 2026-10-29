# Doc conventions

How to write Dealphabet docs so later steps can rely on them.

## One topic per file

Put new material in the file that already owns that topic. The index is [docs/README.md](../README.md). Do not append notes to raw research exports under `docs/research/`. Add a new research file, or summarize into `landscape.md` and say what you added.

## IDs

Stories use stable IDs that are never reused.

- App stories: `APP-01`, `APP-02`, …
- De-Google Gmail stories: `GM-01`, `GM-02`, …
- A future plugin picks its own short prefix and records it in that plugin's `overview.md`.

If a story is dropped, leave the ID in place with a one-line "Removed" note and the date. Do not renumber.

## Story shape

```markdown
### APP-01. Short name

As a first-time user, I want a short privacy promise, so that I know my mail never leaves this machine unless I send it.

Acceptance:

- Given I launch the app for the first time, the promise is shown before the plugin catalog.
- The step finishes with AI off.
```

- Role, want, and reason, in that order.
- Acceptance is testable. "Given / when / then" or a plain checklist both work.
- Every plugin story says the step finishes with AI off, unless the story is itself an optional AI add-on. Optional AI stories say what the user can already do with AI off, and that turning AI off returns them to that path.

## Flows

Flows live in `user-flows.md` for that area, as mermaid flowcharts. Name nodes in camelCase with no spaces. A flow step maps to one or more story IDs. Mention those IDs in the paragraph under the diagram.

## Decisions and open questions

- Something we have agreed: a dated row in [decisions.md](../decisions.md), with the decision and the reason.
- Something we have not agreed: a bullet in the `open-questions.md` next to the area it affects (`docs/app/` or `docs/plugins/<plugin-id>/`).
- Do not record a tech stack, a library, or an architecture boundary as a decision before Step 3 of that area.

## Architecture

Step 3 notes go in `architecture.md` next to the area: [docs/app/architecture.md](../app/architecture.md) for the app, and `docs/plugins/<plugin-id>/architecture.md` for each plugin. The repo layout is in [docs/app/project-structure.md](../app/project-structure.md). A library named in these docs is a candidate. It is agreed before it is added in Step 4.

## Plugins and AI

A plugin's journey is complete with the AI assistant off and no model downloaded. AI stories are extra help on top of a path that already works. Flows draw the no-AI path as the main path.

## Design

Design frames are HTML files in [docs/design/frames](../design/frames). The app has the `app` folder. Each plugin has a folder named with its plugin id. Their PNGs are rendered to `docs/design/review/<area>/`. The rules are in [docs/design/frames.md](../design/frames.md).

Each area also has `design/screens.md`, listing frame name and story IDs. Frame names are kebab-case. A frame that needs the assistant ends in `-ai` and sits on top of a frame that already works with AI off.

## New plugin folder

```
docs/plugins/<plugin-id>/
  overview.md
  user-stories.md
  user-flows.md
  open-questions.md
  design/screens.md
```

`<plugin-id>` is lowercase, hyphenated, and stable (`degoogle-gmail`). Add a frames folder with that same id, `docs/design/frames/<plugin-id>/`. Add `architecture.md`, `test-data-rules.md`, and `test-data.md` when the plugin reaches Step 3. How the two test-data files are written is in [test-data.md](test-data.md). Its code goes in `plugins/<plugin-id>/`, as in [project-structure.md](../app/project-structure.md). After adding the folder, link it from [docs/README.md](../README.md) and add a row to the status table in [approach.md](approach.md).
