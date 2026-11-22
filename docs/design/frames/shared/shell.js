// Draws the app shell at the left edge of a frame, from the body's data attributes:
//   data-nav      gmail | downlink | catalog | settings   (the highlighted item, none if absent)
//   data-plugins  installed (default, Uplink only) | both (Uplink and Downlink) | none | off
//   data-ai-on    present when the assistant is on, so the assistant button shows.
//                 It is filled while the frame has an .ai-panel open.
//   data-jobs     JSON list of [title, meta, percent, state] for running jobs, state
//                 "paused" for a paused one, shown in
//                 the status bar along the bottom, as in Dolphin
// A frame with data-shell="none" has no shell.
(function () {
  const body = document.body;
  // A tick box that is partly on: HTML has no attribute for it.
  for (const box of document.querySelectorAll("input[data-mixed]")) box.indeterminate = true;

  if (body.dataset.shell === "none") return;

  const nav = body.dataset.nav || "";
  const plugins = body.dataset.plugins || "installed";
  const jobs = body.dataset.jobs ? JSON.parse(body.dataset.jobs) : [];

  // Places panel rows, with Lucide icons from icons.css.
  const link = (id, icon, text) =>
    `<a class="shell-link${nav === id ? " active" : ""}"><span class="i md i-${icon}"></span>${text}</a>`;

  let pluginList;
  if (plugins === "none") pluginList = `<p class="shell-empty">None installed yet</p>`;
  else if (plugins === "off") pluginList = `<p class="shell-empty">None turned on</p>`;
  else if (plugins === "both") pluginList = link("gmail", "mail", "Uplink") + link("downlink", "satellite-dish", "Downlink");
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

  const shell = document.createElement("aside");
  shell.className = "shell";
  shell.innerHTML = `
    <div class="shell-brand"><span class="shell-logo"></span>Freeorbit</div>
    <div class="label">Plugins</div>
    ${pluginList}
    <div class="shell-gap"></div>
    ${link("catalog", "layout-grid", "Catalog")}
    <div class="shell-spacer"></div>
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
  bar.className = "statusbar";
  bar.innerHTML = status;
  body.append(bar);
})();
