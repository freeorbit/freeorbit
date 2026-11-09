# app decisions

Decisions in app that are in force, newest on top. Cite one by its ID, and find it with `wf doc:find <ID>`. Add one with `wf decision add app`.

| ID | Date | Decision | Why | Status |
| --- | --- | --- | --- | --- |
| D-APP-029 | 2026-11-06 | The hand-over dialog lists every item with a checkbox and a ticked count; after the send a notice offers Open Downlink, and the receiver says how many were new. | APP-37 says each item is seen before it goes, and the user needs to know the send happened. | active |
| D-APP-028 | 2026-11-06 | Send to Downlink shows a forward arrow, and the hand-over dialog says only what is shown goes; Downlink's companies page keeps its help, search, and list around arrivals. | The frames follow what the app can know and show; no plugin knows another's icon. | active |
| D-APP-022 | 2026-11-04 | Chunk 19e publishes a tried draft as a GitHub release (APP-27); 19j sets up the update host and key (APP-38), and earlier copies install by hand. | Ken wanted releases now, before the domain or a public repo; few testers make manual installs cheap. | active |
| D-APP-021 | 2026-11-04 | Ken accepted APP-27 as reworded, and APP-38; neither needs a frame. | No screen changes. | active |
| D-APP-019 | 2026-11-04 | The repo is freeorbit/freeorbit in the Freeorbit GitHub organization, moved from Ken's own account. | The project has its own home, ready for more people. | active |
| D-APP-027 | 2026-11-03 | Settings holds tool servers, and each plugin says in plain words what it may use, with Ask each time, Allow, or Off per line. | One app-wide tool and sentence could not serve several plugins; a model still calls nothing. | active |
| D-APP-025 | 2026-11-03 | APP-27 splits into APP-34 build, APP-35 sign and stage, APP-36 pre-releases, and APP-27 publish; only publishing waits on the domain. | Everything but publishing can be built before the host and the rename. | active |
| D-APP-024 | 2026-11-03 | Ken accepted APP-27 and APP-34 to APP-36; they need no frames. | No screen changes. | active |
| D-APP-023 | 2026-11-03 | Supported systems are Linux with glibc 2.39 or newer and 64-bit Windows 10 and 11, listed in the README and every release's notes. | The AppImage built on Ubuntu 24.04 sets that floor, and users must learn it before downloading. | active |
| D-APP-013 | 2026-11-03 | The identifier is org.freeorbit.desktop, crates and keychain names take the freeorbit prefix, and the renamed app starts with fresh data; logs keep old names. | Only pre-release installs had old data, and a log records what was true then. | active |
| D-APP-012 | 2026-11-03 | The app is named Freeorbit, on a space theme: a journey out of the pull of the services people depend on, on a course they set. | Ken chose it; the owning shortlist was taken, and freeorbit.org and the name were free. | active |
| D-APP-011 | 2026-11-03 | The next plugin after Uplink is Data requests; photos, data brokers, and passwords come later. | It goes past Google, stays a guide, and tests deadlines and sharing between plugins. | active |
| D-APP-010 | 2026-11-03 | Each plugin gets its own name, a coinage that can be searched and owned, not a name about leaving Google. | Dealphabet names Google's parent company, a trademark, and defines the app by what it leaves. | active |
| D-APP-009 | 2026-11-02 | The app is a plugin ecosystem for putting people in control of their digital life, not only for leaving Gmail; AI stays optional. | Ken broadened the vision, with Gmail the first plugin. | active |
| D-APP-026 | 2026-11-01 | The app, not the model, calls the user's one configured tool once per Find or Check, over HTTP, with https off this network. | A model calls nothing, it works with any model, and a page cannot start a second call. | active |
| D-APP-008 | 2026-10-27 | No telemetry and no crash reports, opt-in or otherwise. | It matches the privacy promise on the first screen, with nothing to explain or leak. | active |
| D-APP-007 | 2026-10-27 | The project stays in a private repo until it is mature enough to open source. | Early docs and design change quickly; open source is the destination. | active |
| D-APP-006 | 2026-10-27 | Linux and Windows first, macOS later. | Those are the two desktops we can build and test first. | active |
| D-APP-005 | 2026-10-27 | The app is plugin-based, each plugin shipping its own UI and backend, with built-in plugins first and community ones later. | A plugin boundary keeps later jobs from becoming a rewrite. | active |
| D-APP-004 | 2026-10-27 | With AI on, a local model is the default and a cloud model a further opt-in, and the app may download a recommended local model. | Local-first matches the privacy goal, and cloud stays for those who want it. | active |
| D-APP-003 | 2026-10-27 | The AI assistant is optional: every plugin finishes its journey with no model, and AI only adds help on top. | Plugins must be useful alone, and some users will not want a large local model. | active |
| D-APP-002 | 2026-10-27 | The default user is non-technical, and power users get an advanced mode. | Hiding IMAP, app passwords, and Takeout behind advanced mode keeps the default path short. | active |
| D-APP-001 | 2026-10-27 | The first plugin covers the whole Gmail move: provider, mail, contacts, calendar, forwarding, linked accounts, the email change on each, contacts told, stragglers, then retiring Gmail. | The pain is the full move, and no single app does it. | active |
