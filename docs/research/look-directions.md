# Look directions

Research for a more distinctive Freeorbit look, 2026-12-05, after feedback that Deep orbit ([looks/freeorbit.md](../design/looks/freeorbit.md)) feels generic and generated. Decided as the Nebula refinement below (D-DS-200 to D-DS-203); the look itself is [looks/freeorbit.md](../design/looks/freeorbit.md).

## The five drawn options

Each is the real frame markup of four key screens (`app-catalog`, `gm-overview`, `gm-move`, `dr-overview`) with one stylesheet on top, in [look-directions/](look-directions). No layout changed. To shoot them again: `docs/research/look-directions/run.sh <look> <light|dark>`, which writes to `.cache/view/looks/`.

| Option | From | Palette | Type | Shape |
| --- | --- | --- | --- | --- |
| B. Mission Manual (`manual.css`) | NASA 1975 standards manual, Swiss modernism | Paper #f1eee6, ink #121212, red #d6301f | Archivo; Archivo Narrow caps | Square; ruled, numbered sections; black sidebar |
| C. Flight Console (`console.css`) | Mission control, DSKY, telemetry | Warm black #0f100d, amber #ffb547 | IBM Plex Sans, Plex Mono, Plex Sans Condensed | 2px; plotting grid; P01 tags |
| D. Star Atlas (`atlas.css`) | Bayer, Flamsteed, Burritt atlases | Parchment #efe6d3, ink #22190f, vermilion #a6361c | Newsreader; Alegreya Sans SC | Double rules; plates I–IV; constellation margin |
| E. Ground Station (`station.css`) | Ham radio, QSL cards, tracking stations | Putty #dedbd1, chassis #2c3833, orange #c84b11 | Barlow; Barlow Semi Condensed | 5px; label plates; raised keys |
| F. Sunrise Colony (`colony.css`) | 1970s NASA Ames colony art, solarpunk | Cream #f5ede0, teal #18403f, terracotta #b9472a | Young Serif; Hanken Grotesk | Pill buttons; soft cards; sunrise sidebar |

What any of them needs before it can be a built-in look:

- **A sidebar fill token.** Manual, Station, and Colony draw a dark sidebar on a light page, but `--color-shell` also fills recessed boxes such as the catalog's Coming later rows, so the sidebar needs its own token.
- **Group-box knobs.** A top rule in place of the frame, a numbered title, and a label plate are not reachable through today's `--legend-bg` alone.
- **A bundled font.** Each uses an OFL face other than Noto Sans, against [brand.md](../design/brand.md#color-and-type) today.
- **Contrast.** The hex values are first drafts, checked by eye only.

## The research

Notes from a research pass on the same day. Hex values marked (src) come from a cited source; (sugg.) are suggestions that need a contrast check.
### 1. What reads as "AI-generated / generic SaaS" (2025–2026)

The sources agree on the following tells. Most are practitioner blogs, wikis and one small benchmark, so treat them as consensus, not controlled studies.

- **Typeface is the strongest tell.** Inter, used for both body and display, is the most often named. A benchmark of Claude's unguided output found Inter in 8 of 10 specimens. The same benchmark lists Outfit, JetBrains Mono, DM Sans, Playfair Display, Cormorant Garamond and Space Grotesk as the next most common choices. Other sources name Space Grotesk as the model's "edgy default", along with Plus Jakarta Sans and Geist. ([benchmark](https://dmwyatt.github.io/web-tools/claude-frontend-aesthetics-benchmark), [Kosta Canatselis, Jul 2026](https://world.hey.com/kostac/spot-the-slop-a-ui-designer-s-guide-to-fixing-ai-defaults-4c448c9c), [Laith ban list](https://github.com/Laith0003/ux-skill/wiki/Anti-AI-slop-ban-list))
- **Indigo, purple and blue gradients.** Writers trace these to Tailwind UI's `bg-indigo-500` default. Adam Wathan apologised for it in a tweet in August 2025. Because models learn from training data, they regress to that mean. ([DEV, Alan West](https://dev.to/alanwest/why-every-ai-built-website-looks-the-same-blame-tailwinds-indigo-500-3h2p))
- **Dark backgrounds with glow, neon and cyan accents.** Pixelslop flags a dark background combined with a saturated glow shadow, and cyan or neon text on dark, as severity-3 tells. The benchmark's most common backgrounds are near-black blue-greys (#161b22, #12121a, #18181b), with off-white text (#fafafa, #e6edf3). ([pixelslop catalog](https://cdn.jsdelivr.net/npm/pixelslop@0.3.8/dist/skill/resources/ai-slop-patterns.md), [Fountain Institute, Jeff Humble](https://www.thefountaininstitute.com/blog/signs-vibe-coded-ui))
- **Cards everywhere.** This covers nested cards, three equal cards in a row, identical radius, padding and height, rounded corners of 8–20 px with a shadow, an icon above every heading, and a coloured left stripe on panels. ([Refero anti-slop](https://raw.githubusercontent.com/referodesign/refero_skill/f78b4eccf112d7a179b92afeafdd7e8684560ac2/references/anti-ai-slop.md), Canatselis, Humble)
- **Small tells.** Emoji used as icons, status dots that map to no real state, monospace used for a "tech vibe" on non-code text, gradient text, glassmorphism, fade-up on every element, and the stack of shadcn, Lucide and Tailwind spacing. ([Humble](https://www.thefountaininstitute.com/blog/signs-vibe-coded-ui), pixelslop, [Laith ban list](https://github.com/Laith0003/ux-skill/wiki/Anti-AI-slop-ban-list))
- **The recommended remedies.** Pick a palette from the product's values. Use one dominant colour, one accent and one neutral, and treat colour as a budget with a meaning. Choose a committed display face plus a readable body face. Group by whitespace and type instead of boxes, and save cards for things the user acts on independently. Vary scale on purpose. Build depth from surface levels, not glow. Design the empty, error and loading states. (Humble, Canatselis)

**How the current "Deep orbit" look scores.** Midnight navy (#0b1222), a sky-blue accent (#62c6f2), soft glow, and 10–12 px rounded 1px-outlined cards on every surface hit four of the most-cited tells: dark blue base, cyan accent, glow, and uniform rounded cards. Noto Sans is not on the lists, but in this setting it reads as a neutral default.

---

### 2. Directions

#### 2.1 NASA 1975 "Worm" modernism (Danne & Blackburn)
- **Traits.** Flush-left, ragged-right text. Helvetica Light for identification and Helvetica Medium for headings. A strict grid that sets margins, gutters and folios, with one column for brochures and two for technical publications. Open space over crowding, no ornament, borders or shadows, and uniform stroke weight. NASA Red is used only on white or light neutrals, with warm grey and black as companions. ([brand-genome summary of the 1976 manual](https://brand-genome.github.io/brands/nasa/), [NASA scan, NHB 1430.2](https://www.nasa.gov/sites/default/files/atoms/files/nasa_graphics_manual_nhb_1430-2_jan_1976.pdf))
- **Palette.** Worm red Pantone 179, **#E03C31 (src)**. The insignia red is different: Pantone 185, #FC3D21. ([Wikipedia](https://en.wikipedia.org/wiki/NASA_worm)) Suggested neutrals: warm grey #8C8A85, paper #F4F2EE and black #1A1A1A **(sugg.)**.
- **History.** Commissioned in 1974 under the NEA Federal Graphics Improvement Program. Retired in 1992, then reinstated as a secondary logo in 2020. Standards Manual reissued the manual in 2015 after a Kickstarter. ([Wikipedia](https://en.wikipedia.org/wiki/NASA_worm), [Design Week](https://www.designweek.co.uk/inspiration/nasa-graphics-standards-manual-by-danne-blackburn/))
- **Type (OFL).** Helvetica itself is not open. Neo-grotesk OFL options: Instrument Sans, Schibsted Grotesk, Hanken Grotesk, Familjen Grotesk, and Public Sans, the US Web Design System face, which fits the "public service" idea. Avoid Inter as the Helvetica stand-in, because it is the top AI tell.
- **Fit for Freeorbit.** Strong. Light, quiet, grid-led and confident, and it suits "a course you set". Red as the single accent is a strong signal. Keep it for one meaning, such as the current step or the primary action, and never for errors.
- **Risks.** Swiss minimalism done loosely looks like a generic white SaaS. It needs the grid, the flush-left discipline and a single hot accent to read as intentional. Red is also the colour of danger, so warnings need a separate hue such as amber.

#### 2.2 Mission control and flight-plan documents (Apollo MOCR, Apollo flight plan, checklists)
- **Traits.** The Apollo 11 flight plan ran to 185 pages, one page per hour. Each page has five columns: CMP tasks, elapsed time, the CDR and LMP tasks in the LM, and MCC-H. Abbreviations are defined once. ([National Archives](https://www.archives.gov/exhibits/featured-documents/apollo-11-flight-plan/flight-plan.html), [NASA PDF](https://www.nasa.gov/wp-content/uploads/static/history/alsj/a11/a11-fltplan1.pdf)) Checklists were large: one launch checklist ran to 113 pages, and the CM operations checklist to more than 200. Cuff checklists put steps on the wrist. ([Smithsonian, "The Fourth Crewmember"](https://www.smithsonianmag.com/air-space-magazine/the-fourth-crewmember-37046329/)) The MOCR consoles used CRT displays, and NASA's 1963 memos covered console colour coordination. The 2019 restoration matched the colours from 16 mm film. ([NASA MCC restoration](https://www.nasa.gov/johnson/history/apollo-mcc-restoration/)) Crew Dragon's touch UI is rendered in Chromium. It was designed by stripping screens down to the critical functions, with physical buttons kept for redundancy. ([InfoQ](https://www.infoq.com/news/2020/06/javascript-spacex-dragon/), [Space.com](https://www.space.com/spacex-crew-dragon-touchscreen-astronaut-thoughts.html))
- **Palette.** Console warm grey, CRT on dark, and status lamps. Suggested values: paper #F2F1EC, rule #C9C6BC, ink #22231F, go-green #2F7D4F, hold-amber #B7791F, abort-red #B23A2E **(sugg.)**.
- **Type.** A condensed or DIN-like face for labels (D-DIN, OFL, Datto/Monotype, [Font Squirrel](https://www.fontsquirrel.com/fonts/d-din)), or Barlow. A tabular mono only for times and counts: IBM Plex Mono or Martian Mono.
- **Fit.** Excellent at the structural level. Phases (Prepare, Move, Accounts, Finish) map onto a timeline with a "your column" and a "the service's column". A checklist with step numbers and "GO / HOLD" states gives a calm, procedural guide instead of a dashboard.
- **Risks.** The density and acronyms of a real flight plan would overwhelm everyday users, so borrow the structure, not the jargon. A full "control room" dark UI slides back into the AI dark-glow look.

#### 2.3 Apollo DSKY and phosphor displays (Uplink and Downlink)
- **Traits.** The DSKY was an electroluminescent panel with segmented numerals in a fixed grid. Unlit segments and labels stay faintly visible, and the colour is described as blue-green to green. ([Hackaday 2017](https://hackaday.com/2017/05/29/re-creating-the-apollo-dskys-display/), [Hackaday 2021](https://hackaday.com/2021/08/02/apollo-dsky-display-glows-again)) CRT phosphors commonly approximate P1 green as **#33FF33** and P3 amber as **#FFB000** (src, hobbyist wavelength conversions; [Monochrome monitor](https://wikipedia.com/wiki/Amber_screen), [xybre table](https://publish.obsidian.md/xybre/permalink/e397c38e-aa6f-45eb-831f-f02a3836abc4)).
- **Type.** Departure Mono (OFL, Helena Zhang, a pixel mono; [GitHub](https://github.com/rektdeckard/departure-mono)) for one or two readouts, such as a step count or progress.
- **Fit.** Weak as a whole theme, useful as a detail. A single "readout" component for counts ("312 of 1,040 messages moved") nods to telemetry without making the app a terminal.
- **Risks.** Pixelslop flags monospace on non-code text, and neon on dark is the main glow tell. Saturated green or amber on dark also halates for readers with astigmatism. Use it only as a small accent, desaturated on a light theme.

#### 2.4 Celestial cartography and astronomical plates (Bayer, Flamsteed, Burritt)
- **Traits.** Copperplate engraving and fine line work. Burritt's 1833 atlas has hand-colouring in pastel yellow, pink and blue, while later editions also used green and tan. Plates come in square, oval and round sections. ([Princeton Graphic Arts](https://graphicarts.princeton.edu/2017/06/07/geography-of-the-heavens/), [PBFA](https://pbfa.org/books/atlas-designed-to-illustrate-the-geography-of-the-heavens)) Other features: graticule grids, star magnitudes as graded dots, constellation lines, and italic serif labels.
- **Palette.** Suggested values: rag paper #F3EEE2, engraving ink #23262E, hand-colour yellow #E9D9A0, rose #E3B9B0, sky wash #B9CBD6, sepia rule #9A8B72 **(sugg.)**.
- **Type.** A serif with engraved character for headings, such as Fraunces at low "wonk" or optical size, Newsreader, or Libre Caslon, paired with a quiet sans for UI such as Hanken Grotesk or Public Sans.
- **Fit.** Good for warmth and an "everyday people" feel. Star-chart graticules and dotted constellation lines make a natural progress map, with services as stars and the move as a course drawn between them. It is calm, not dramatic.
- **Risks.** Pastiche, such as a "parchment" texture, quickly looks kitsch. Fine engraved lines vanish at small sizes and in low contrast. Keep line art at 1.5 px or more and keep text on solid paper colour. Playfair and Cormorant are on the AI-default list, so do not use them for the serif.

#### 2.5 Technical drawing, blueprint and cyanotype; NASA technical reports
- **Traits.** White line on Prussian-blue ground, or blue line on white (the diazo "blueline"). Title blocks, dimension lines, callout leaders, revision tables, sheet numbers and a monoline lettering style. Prussian blue is **#003153 (src)** ([Wikiwand, Prussian blue](https://wikiwand.com/simple/articles/Prussian_blue)). Cyanotype runs from light to deep Prussian blue depending on exposure ([Cyanotype, Wikipedia](https://Www.wikipedia.org/wiki/Cyanotype)).
- **Palette.** Suggested values: blueline ink #1F4E79 on #F5F3EC, or a deep cyanotype #0F3A5C with paper-white #EEF1EE line work **(sugg.)**.
- **Type.** IBM Plex Sans and Plex Mono (OFL, engineering heritage), or Red Hat Text with Red Hat Mono. Use small caps only in title blocks.
- **Fit.** Medium to good in the light "blueline" form. A "sheet" per phase with a title block (Phase 2 of 4: Move, sheet 3) gives orientation. Callout leaders can explain screens without modals.
- **Risks.** The dark-blue blueprint form is close to the current navy. It would read as "the same, with grid lines" and risks the AI dark-blue look. Use light paper with blue ink instead.

#### 2.6 JPL "Visions of the Future" and Swiss/Soviet space posters
- **Traits.** The JPL posters were made in 2016 by the in-house Studio, some with Invisible Creature. They draw on the WPA national-park posters and 1930s Art Deco, with flat colour fields, limited palettes and big horizons. ([JPL gallery](https://www.jpl.nasa.gov/galleries/visions-of-the-future), [Fast Company](https://www.fastcompany.com/3056518/check-out-nasas-new-wpa-inspired-ads-for-space-tourism)) Soviet space graphics are dominated by red, with deep blues and black for space, utopian themes and anonymous illustrators. ([Daily Art](https://www.dailyartmagazine.com/soviet-space-posters/), [Phaidon/It's Nice That](https://www.itsnicethat.com/articles/alexandra-sankova-soviet-space-graphics-phaidon-publication-310320))
- **Palette.** WPA-like suggestions: ochre #D9A441, rust #B5562F, teal #2E6F73, cream #F1E6CF, ink #2B2A33 **(sugg.)**.
- **Type.** Poster headings in a characterful grotesk such as Bricolage Grotesque, Familjen Grotesk or Archivo (variable widths). Body text in a plain sans.
- **Fit.** Good for illustration only: onboarding, empty states, the "Finish" moment and the website. Too loud as the chrome of a productivity app.
- **Risks.** Retro poster styling is now common on merchandise. Soviet propaganda carries political baggage, and red with stars is easy to misread.

#### 2.7 Mission patches and emblems
- **Traits.** Crews direct the patch design, and the final art is enlarged to six times patch size for embroidery. Patches show mission-specific symbols and often the crew names. Apollo 11 left the names off and used "11" so it would read in any language. Typical elements are a round or shield border, a stitched edge, few flat colours and type set on a curve. ([Mission patch](https://en.wikipedia.org/wiki/Mission_patch), [AIGA Eye on Design](https://eyeondesign.aiga.org/for-a-brief-moment-in-every-nasa-mission-astronauts-become-designers/))
- **Fit.** A strong idea for per-move or per-plugin badges: a "patch" earned when a move finishes (Gmail to X, 2026). It is personal and warm, and it gives each completed move an identity.
- **Risks.** Patches are detailed and look busy below 48 px. Badges can slide into gamification, which conflicts with "calm".

#### 2.8 Ham radio and QSL cards; ground-station telemetry
- **Traits.** The call sign is the hero element, set large in a bold, often all-caps poster face. The reverse carries a contact log with boxes for date and GMT, frequency and mode checkboxes (SSB, CW, RTTY, AM). Red, blue and black are the most common inks, and cards were printed in local shops, from minimal to maximal. ([Creative Boom on *QSL?*, Standards Manual, 2022](https://www.creativeboom.com/the-edit/qsl/), [Fast Company](https://www.fastcompany.com/90797736/inside-the-fascinating-world-of-ham-radio-qsl-cards), [Selectism](https://selectism.substack.com/p/the-graphic-design-of-ham-radio-qsl))
- **Palette.** Two-colour print on card stock. Suggested values: card #F4EFE4, QSL red #C8372D, QSL blue #1E4FA3, ink #1C1C1C **(sugg.)**.
- **Type.** A bold grotesk for headings (Archivo Black, Familjen Grotesk Bold, Bricolage Grotesque). Body in Public Sans or Hanken Grotesk. Plex Mono for logged values.
- **Fit.** Very good, and it is unique to the naming. "Uplink" sends a request and "Downlink" receives data, and a confirmation is literally a QSL ("do you confirm receipt?"). Each data-access request could be shown as a QSL-style receipt card with date, service, method and status boxes. The two-ink print look is warm, human and not glossy.
- **Risks.** Too much ham jargon (RST, 73) alienates people. Keep the form and drop the codes.

#### 2.9 Voyager Golden Record and Pioneer plaque line diagrams
- **Traits.** Monoline engraved diagrams on metal. The Pioneer plaque is gold-anodised 6061-T6 aluminium, about 0.38 mm deep. ([Pioneer plaque](https://Wikipedia.com/wiki/Pioneer_plaque)) The pulsar map has 14 lines radiating from the Sun, and line length encodes distance. The record cover shows the stylus position, the hydrogen-transition unit and binary time notation. Jon Lomberg was design director for the record. ([NASA, Golden Record cover](https://science.nasa.gov/mission/voyager/golden-record-cover), [Wikipedia](https://www.wikipedia.org/wiki/Voyager_Record))
- **Palette.** Suggested values: anodised gold #C9A54C, or as a duotone engraved ink #2A2A2A on #EDE6D6 **(sugg.)**.
- **Fit.** Good for one icon or illustration language: monoline, diagrammatic and self-explanatory, with "instructions that need no words". It suits a guide that explains itself.
- **Risks.** Gold metallic surfaces look cheap on screen. Use the line language, not the material.

#### 2.10 Solarpunk and "hopeful space"
- **Traits.** Warm daylight palettes, leaf greens, terracotta, solar blue, warm yellow and soil tones. It explicitly rejects dystopian neon, cold clinical blue-greys and stark white. ([daisyUI trends](https://trends.daisyui.com/trend/solarpunk/), [style guide](https://ggprompts.github.io/htmlstyleguides/styles/solarpunk.html))
- **Palette.** Terracotta **#C67A4B**, Sunbeam Gold **#F0A830**, Honey Amber **#D4922A**, Solar Orange **#E8762B (src, style guide)**. Suggested ground: warm off-white #F6F1E7 **(sugg.)**.
- **Fit.** Matches "local-first, at your own pace, out of the giant's pull" in mood. It pairs well with D (charts) or H (QSL).
- **Risks.** On its own it reads as an eco or lifestyle brand, not a tool. The orange and gold accents fail text contrast on light grounds, so use them for fills and darken them for text.

#### 2.11 Contemporary references (what is distinctive)
- **Teenage Engineering.** Monospace across everything, a restricted palette of orange (#FF6600 or #FF6A00, sources disagree), black and grey, 1px grid gaps, square corners, and each mode filling the full screen. ([Blake Crosley analysis](https://blakecrosley.com/guides/design/teenage-engineering)) The lesson is constraint, not the look itself.
- **Rocket Lab.** Custom wordmark, red **#E12726** per an unofficial scrape; its brand team also designs patches and livery. ([Rocket Lab](https://rocketlabusa.com/updates/introducing-our-new-look), [Brandfetch](https://brandfetch.com/rocketlabusa.com))
- **Varda.** In-house brand. Cerulean #00AEEF per an unofficial Brandfetch scrape. ([Brandfetch](https://brandfetch.com/varda.com))
- **ESA.** A system with a highlight colour for each area; its typography pages are restricted. ([ESA brand manual](https://brand.esa.int/mp-files/brand-manual-brand-architecture-open-version.pdf/))
- **JAXA.** No sourced design-system material found.
- **Hubble and JWST image processing.** Images start greyscale, and colour is assigned by wavelength order (longest red, shortest blue). STScI calls this "representative colour". ([NASA Webb explainer](https://science.nasa.gov/mission/webb/science-overview/science-explainers/how-are-webbs-full-color-images-made), [Astronomy.com](https://www.astronomy.com/science/jwst-sees-light-invisible-to-the-eye-these-scientists-decide-how-to-color-it)) This is an idea for phase colours ordered like a spectrum, not a palette to copy. Nebula purples are exactly the AI gradient.

---

### 3. Typefaces (open-licensed, bundleable)

| Use | Recommended | Notes |
| --- | --- | --- |
| Neo-grotesk UI (directions A, B, H) | Public Sans, Instrument Sans, Schibsted Grotesk, Hanken Grotesk | All OFL (Google Fonts). Public Sans comes from USWDS, a civic-service tone. |
| DIN / labels (B, E) | D-DIN (OFL 1.1, Datto/Monotype, Charles Nix, Latin-1 only), Barlow | [D-DIN](https://www.fontsquirrel.com/fonts/d-din). Check language coverage: D-DIN is narrow, so Barlow is the safer choice. |
| Characterful display (F, H) | Bricolage Grotesque, Familjen Grotesk, Archivo | OFL. Use for headings only. |
| Serif (D, J) | Newsreader, Fraunces, Libre Caslon | OFL. Avoid Playfair and Cormorant (AI defaults). |
| Mono, for data only | IBM Plex Mono, Martian Mono, Red Hat Mono, Departure Mono (accent) | OFL. JetBrains Mono is Claude's default mono, so avoid it as a signature. |
| Accessibility-first body | Atkinson Hyperlegible Next and Mono (Braille Institute, Feb 2025) | The original is OFL ([Wikipedia](https://en.wikipedia.org/wiki/Atkinson_Hyperlegible)). Confirm the Next and Mono licence in the package. |
| **Avoid as a signature** | Inter, Space Grotesk, Space Mono, Geist, Plus Jakarta Sans, Outfit, DM Sans, JetBrains Mono | Named in AI-default lists. Space Grotesk's name makes it the obvious "space" cliché. |

Non-OFL Helvetica clones: Nimbus Sans is AGPL/GPL with a font exception, and TeX Gyre Heros uses the GUST licence. Check before bundling. Noto Sans, the current face, is OFL and has the widest script coverage. Keeping Noto as a fallback for non-Latin scripts is sensible whatever the primary face.

### 4. Accessibility notes

- **Light text on dark halates** for readers with astigmatism and myopia. If dark stays, avoid pure black, use a dark grey such as #121212, avoid saturated accents, and avoid thin weights. Offer both themes and follow `prefers-color-scheme`. ([Smashing, Apr 2025](https://smashingmagazine.com/2025/04/inclusive-dark-mode-designing-accessible-dark-themes/), [BOIA](https://www.boia.org/blog/dark-mode-can-improve-text-readability-but-not-for-everyone))
- **Paper palettes.** Warm off-white (#F3EEE2) with near-black ink (#23262E) is about 14:1. The risks are mid-tone accents (ochre, terracotta, hand-colour pastels) used for text, which fail 4.5:1. Use them for fills and darken them for text. Avoid paper textures behind text.
- **All caps** slows reading of running text. The general finding (Tinker, Microsoft: lowercase is 5–10% faster) has one exception: uppercase helps at very small sizes near acuity. NN/g advises caps only for short glanceable labels. ([NN/g](https://www.nngroup.com/articles/glanceable-fonts/), [Vision Research 2007, PMC2016788](https://pmc.ncbi.nlm.nih.gov/articles/PMC2016788), [Microsoft](https://learn.microsoft.com/typography/develop/word-recognition)) Keep caps to labels of one to three words, with letter-spacing around 0.04–0.08 em and no smaller than 11–12 px.
- **Monospace body text** is a known AI tell and lowers reading density. Keep it for values, times, counts and IDs, with tabular figures.
- **Colour meaning.** Directions with one hot accent (A, B, H) must not use that accent for errors too. Pair every status colour with a word or icon (Humble's "status dots that signal nothing").
- **Fine line art** (D, E, I) needs a stroke of at least 1.5 px at 1x and a 3:1 non-text contrast (WCAG 1.4.11).

## The Nebula refinement

None of the five options above was taken. Ken chose to refine Deep orbit instead, toward the colours of a nebula picture he supplied, on 2026-12-05. Approved by Ken on four key screens on the `nebula-final` ask page, and recorded as D-DS-200 to D-DS-203:

- **Space.** Neutral blue-black page #0b1119. Panels, sidebar and status bar are tinted glass over the sky. A teal space from the picture read green, and was dropped.
- **Accent.** Amber #eba24f. Sea-green #6cc6bb, the picture's glow, for info and in progress. Waiting moves to copper #e59a6c so it is not confused with amber.
- **The sky.** One nebula behind the whole window, sidebar and status bar included: rust, teal and cream gradients from the picture, a few stars in the sidebar, and a faint grain (2%) so the gradients do not band. Stronger grain (7%) showed as noise.
- **Type.** Noto Sans throughout, as today. Noto Serif, Noto Serif Display, five monospaced faces, and JetBrains Mono were tried and declined. Noto Serif Display loses its hairlines under about 30px.
- **Boxes and layout.** Exactly as today: a look changes colours, fills, lines and the sky, never where a piece sits. A box title still sits on the frame line; the patch that hides the line is painted with the same sky, fixed to the window, so it cannot be seen. Capitals as today.
- **Checked.** `nebula/rects.mjs` measures every element with and without the look: 0 of 825 moved or resized on the four screens. Contrast of each accent was checked (7:1 or more on the page); every pair, a light theme, and the other screens are not yet.

The look is one stylesheet, [look-directions/nebula/nebula.css](look-directions/nebula/nebula.css), over the Freeorbit look. The rounds that led to it are in this doc, not kept as files. To shoot a frame: `node docs/research/look-directions/nebula/shoot.mjs .cache/view/pick "none+nebula" <frame.html>`.

### Ideas raised, still open

- **A backdrop per look (Q-164, Q-165).** Each look supplies its own sky as a value (`--sky` here), with the page, sidebar, header and status bar clear over it and panels as tinted glass. Built-in looks could ship gradients or a bundled picture; community looks, being data only, gradients only unless a checked picture file is allowed. A solid-panels setting and looks with no backdrop, such as Breeze, keep opaque panels; text contrast is checked against the brightest part of each backdrop; the status bar's blur is checked on slow graphics.
- **The reference picture itself** could be a backdrop only once its source and licence are known.
