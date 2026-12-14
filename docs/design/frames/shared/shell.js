// Draws the app shell at the left edge of a frame, from the body's data attributes:
//   data-nav      gmail | downlink | crosslink | catalog | settings   (the highlighted item, none if absent)
//   data-plugins  installed (default, Uplink only) | both (Uplink and Downlink) | all (with Crosslink) | none | off
//   data-ai-on    present when the assistant is on, so the assistant button shows.
//                 It is filled while the frame has an .ai-panel open.
//   data-sidebar  collapsed for the rail of icons (D-DS-181); otherwise the full
//                 sidebar. Its button is first in the status bar either way.
//   data-title-bar  system for the system's frame; otherwise the window's own
//                 buttons are drawn in its top right corner, as the app draws
//                 them (D-DS-173), on every frame, data-shell="none" too.
//   data-support  card for the yearly support card above Settings (APP-47); in
//                 the rail it is only its heart.
//   data-jobs     JSON list of [title, meta, percent, state] for running jobs, state
//                 "paused" for a paused one, shown in
//                 the status bar along the bottom, as in Dolphin
// A frame with data-shell="none" has no shell.
(function () {
  const body = document.body;
  // A tick box that is partly on: HTML has no attribute for it.
  for (const box of document.querySelectorAll("input[data-mixed]")) box.indeterminate = true;

  if (body.dataset.titleBar !== "system") windowButtons();
  if (body.dataset.shell === "none") return;

  const nav = body.dataset.nav || "";
  const plugins = body.dataset.plugins || "installed";
  const jobs = body.dataset.jobs ? JSON.parse(body.dataset.jobs) : [];

  const rail = body.dataset.sidebar === "collapsed";

  // Places panel rows, with Lucide icons from icons.css; larger in the rail.
  const link = (id, icon, text) =>
    `<a class="shell-link${nav === id ? " active" : ""}"><span class="i ${rail ? "lg" : "md"} i-${icon}"></span><span class="shell-name">${text}</span></a>`;

  let pluginList;
  if (plugins === "none") pluginList = `<p class="shell-empty">None installed yet</p>`;
  else if (plugins === "off") pluginList = `<p class="shell-empty">None turned on</p>`;
  else if (plugins === "both") pluginList = link("gmail", "mail", "Uplink") + link("downlink", "satellite-dish", "Downlink");
  else if (plugins === "all") pluginList = link("gmail", "mail", "Uplink") + link("downlink", "satellite-dish", "Downlink") + link("crosslink", "key-round", "Crosslink");
  else pluginList = link("gmail", "mail", "Uplink");

  let status;
  if (jobs.length === 0) {
    status = `<span class="i i-activity"></span><span>Nothing running</span>`;
  } else {
    const [title, meta, pct, state] = jobs[0];
    const more = jobs.length > 1 ? `<span class="muted">and ${jobs.length - 1} more</span>` : "";
    const words = meta ? `${title} · ${meta}` : title;
    status = state === "paused"
      ? `<span class="i i-pause"></span><span>${words}</span>${more}<span class="push">Paused</span>`
      : `<span class="i i-loader-circle busy"></span><span>${words}</span>${more}<span class="push">${pct}%</span><div class="fo-Progress-bar"><span class="fo-Progress-progress" style="width:${pct}%"></span></div>`;
  }

  // The yearly support card (APP-47): a HelpStrip with its Actions part; in the rail, its heart alone.
  function supportCard(inRail) {
    if (inRail) return `<a class="shell-link shell-support-heart" aria-label="Support Freeorbit"><span class="i lg i-heart"></span></a>`;
    return `<aside class="fo-HelpStrip-strip shell-support"><span class="fo-HelpStrip-icon"><span class="i md i-heart"></span></span><div class="fo-HelpStrip-copy"><div class="fo-HelpStrip-title">Freeorbit is free</div><p class="fo-HelpStrip-body">No ads, no investors. If it helped you, help keep it going.</p><div class="fo-HelpStrip-actions"><button type="button" class="fo-Button-button fo-Button-primary fo-Button-small">Support Freeorbit</button><button type="button" class="fo-Button-button fo-Button-quiet fo-Button-small">Not now</button><button type="button" class="fo-Button-button fo-Button-text fo-Button-small">I already gave</button></div></div></aside>`;
  }

  const shell = document.createElement("aside");
  shell.className = rail ? "shell rail" : "shell";
  shell.innerHTML = `
    <div class="shell-brand"><span class="shell-logo"></span><span class="shell-name">Freeorbit</span></div>
    <div class="label">Plugins</div>
    ${pluginList}
    <div class="shell-gap"></div>
    ${link("catalog", "layout-grid", "Catalog")}
    <div class="shell-spacer"></div>
    ${body.dataset.support === "card" ? supportCard(rail) : ""}
    ${link("settings", "settings", "Settings")}`;
  body.prepend(shell);

  if (body.dataset.aiOn !== undefined) {
    const toggle = document.createElement("span");
    const open = document.querySelector(".ai-panel") !== null;
    toggle.className = `ai-toggle${open ? " on" : ""}`;
    toggle.innerHTML = '<span class="i md i-sparkles"></span>';
    body.append(toggle);
  }

  const bar = document.createElement("footer");
  bar.className = rail ? "statusbar beside-rail" : "statusbar";
  bar.innerHTML = `<span class="statusbar-sidebar fo-Button-button fo-Button-plain fo-Button-small"><span class="i i-${rail ? "panel-left-open" : "panel-left-close"}"></span></span>${status}`;
  body.append(bar);
  // The window's own Minimize, Maximize, and Close, each look's drawing, as
  // the ui-kit's WindowGlyph draws them, with the Icon piece's swap (MOD-367).
  function windowButtons() {
    document.documentElement.dataset.titleBar = "own";
    const svg = (set, stroke, shape) =>
      `<svg class="fo-Icon-icon fo-Icon-small fo-Icon-${set}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${stroke}" stroke-linecap="round" stroke-linejoin="round">${shape}</svg>`;
    const pair = (own, standard) => svg("own", 1.75, own) + svg("standard", 1.5, standard);
    const button = (name, glyphs, extra = "") =>
      `<span class="fo-WindowButtons-button${extra}" aria-label="${name}">${glyphs}</span>`;
    const group = document.createElement("div");
    group.className = "fo-WindowButtons-buttons";
    group.innerHTML =
      button("Minimize", pair('<path d="M6.5 12h11"/>', '<path d="m6.5 9.5 5.5 5.5 5.5-5.5"/>')) +
      button("Maximize", pair('<rect x="6.5" y="6.5" width="11" height="11" rx="2.5"/>', '<path d="m6.5 14.5 5.5-5.5 5.5 5.5"/>')) +
      button("Close", pair('<path d="m7 7 10 10M17 7 7 17"/>', '<path d="m7 7 10 10M17 7 7 17"/>'), " fo-WindowButtons-close");
    body.append(group);
  }
})();
