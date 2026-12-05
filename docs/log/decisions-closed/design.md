# design decisions, closed

Decisions in design that a later one replaced, with what replaced them. Cite one by its ID.

| ID | Date | Decision | Why | Status |
| --- | --- | --- | --- | --- |
| D-DS-163 | 2026-11-28 | The Freeorbit look is Deep orbit: midnight navy, the icon's sky blue as accent, a star-yellow highlight, an orbit motif, 12px corners, and Noto Sans throughout. | Calm and guiding as brand.md asks, built on the icon's own colours so the icon is never recoloured, with no font to load. Ken, CH-50 (Q-043). | superseded by D-DS-200 |
| D-DS-121 | 2026-11-23 | Gallery snapshots take nine looks: Breeze and Sage, dark and light, Comfortable and Compact, plus the stress look (light, round, compact, large). | The gate names look, theme, and density; stress breaks pieces first. Ken left the pick to the agent, 2026-11-23. | superseded by D-DS-122 |
| D-DS-120 | 2026-11-23 | Each piece lists the states it can be in; the state gate needs a style and a gallery sample for each. | A state with no prop cannot be reached. Ken sees the list once built, 2026-11-23. | superseded by D-DS-135 |
| D-DS-116 | 2026-11-23 | "An allow-list entry names a decision": the 20 entries there today name none. How do they get one? One decision covers the 20 as the baseline | Each keeps its reason and gains that ID. Any later entry names a decision of its own. | superseded by D-DS-136 |
| D-DS-113 | 2026-11-23 | The page-style gate as worded fails 619 lines today: 284 font, 191 color, 144 frame, fill, and corner. What should it do? Count for each file: may fall, never rise | No page is restyled. A new look value in any page fails, and a rise needs a decision. A later chunk can drive counts down. | superseded by D-DS-136 |
| D-DS-108 | 2026-11-23 | The note says the spec's tables move to a data file that writes the docs. Is that still the way? No: the check reads the docs as they are | The spec stays hand-written. A small data list holds only what prose cannot: the states each piece can be in. | superseded by D-DS-136 |
| D-DS-094 | 2026-11-22 | The frame check fails an unknown class and an inline look value. Look values in a frame's own style block are counted per frame, and may only fall. | 78 frames hold 875 such values for page-only drawings; moving them needs the pages' styles in kit.css first (Ken, 2026-11-22). | superseded by D-DS-099 |
| D-DS-025 | 2026-11-05 | Date fields used the system's date picker, in the computer's own format. | The picker was the most familiar, with no calendar of our own to test. | superseded by D-DS-029 |
| D-DS-023 | 2026-11-03 | Find and Check skip pictures, videos, and video sites when they pick the 3 addresses to read. | A thumbnail took one of the 3 reads in 3 of 4 searches, and a video page holds no steps. | moved to D-GM-062 |
| D-DS-022 | 2026-11-03 | A reply with broken steps offers no Save, Ask each time lists the addresses before reading, and a source is a page that was read. | Nothing junk can be saved, the user sees what is sent, and a source means the guide came from it. | moved to D-GM-063 |
| D-DS-021 | 2026-11-03 | Settings holds tool servers, and each plugin says in plain words what it may use, with Ask each time, Allow, or Off per line. | One app-wide tool and sentence could not serve several plugins; a model still calls nothing. | moved to D-APP-027 |
| D-DS-006 | 2026-10-27 | App screens copied Bitwarden desktop: left nav, a title with a short explanation, and rows with the control on the right. | It was a starting reference before the design direction was set. | superseded by D-DS-005 |
