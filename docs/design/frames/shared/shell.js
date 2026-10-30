// Draws the app shell at the left edge of a frame, from the body's data attributes:
//   data-nav      gmail | catalog | settings   (the highlighted item, none if absent)
//   data-plugins  installed (default) | none | off
//   data-ai       the note under Settings (default "Assistant off")
//   data-ai-on    present when the assistant is on, so the note shows in the accent
//   data-jobs     JSON list of [title, meta, percent] for running jobs, shown in
//                 the status bar along the bottom, as in Dolphin
// A frame with data-shell="none" has no shell.
(function () {
  const body = document.body;
  if (body.dataset.shell === "none") return;

  const nav = body.dataset.nav || "";
  const plugins = body.dataset.plugins || "installed";
  const ai = body.dataset.ai || "Assistant off";
  const jobs = body.dataset.jobs ? JSON.parse(body.dataset.jobs) : [];

  // Places panel rows, with Lucide icons from icons.css.
  const link = (id, icon, text) =>
    `<a class="shell-link${nav === id ? " active" : ""}"><span class="i md i-${icon}"></span>${text}</a>`;

  let pluginList;
  if (plugins === "none") pluginList = `<p class="shell-empty">None installed yet</p>`;
  else if (plugins === "off") pluginList = `<p class="shell-empty">None turned on</p>`;
  else pluginList = link("gmail", "mail", "De-Google Gmail");

  let status;
  if (jobs.length === 0) {
    status = `<span class="i i-activity"></span><span>Nothing running</span>`;
  } else {
    const [title, meta, pct] = jobs[0];
    const more = jobs.length > 1 ? `<span class="muted">and ${jobs.length - 1} more</span>` : "";
    status = `<span class="i i-loader-circle busy"></span><span>${title} · ${meta}</span>${more}<span class="push">${pct}%</span><div class="progress"><span class="s-progress" style="width:${pct}%"></span></div>`;
  }

  const shell = document.createElement("aside");
  shell.className = "shell";
  shell.innerHTML = `
    <div class="shell-brand"><span class="shell-logo"></span>Dealphabet</div>
    <div class="label">Plugins</div>
    ${pluginList}
    <div class="shell-gap"></div>
    ${link("catalog", "layout-grid", "Catalog")}
    <div class="shell-spacer"></div>
    ${link("settings", "settings", "Settings")}
    <p class="shell-note${body.dataset.aiOn !== undefined ? " on" : ""}"><span class="i i-sparkles"></span>${ai}</p>`;
  body.prepend(shell);

  const bar = document.createElement("footer");
  bar.className = "statusbar";
  bar.innerHTML = status;
  body.append(bar);
})();
