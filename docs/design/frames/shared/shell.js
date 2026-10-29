// Draws the app shell at the left edge of a frame, from the body's data attributes:
//   data-nav      gmail | catalog | settings   (the highlighted item, none if absent)
//   data-plugins  installed (default) | none | off
//   data-ai       the note under Settings (default "Assistant off")
//   data-ai-on    present when the assistant is on, so the note shows in the accent
//   data-jobs     JSON list of [title, meta, percent] for running jobs
// A frame with data-shell="none" has no shell.
(function () {
  const body = document.body;
  if (body.dataset.shell === "none") return;

  const nav = body.dataset.nav || "";
  const plugins = body.dataset.plugins || "installed";
  const ai = body.dataset.ai || "Assistant off";
  const jobs = body.dataset.jobs ? JSON.parse(body.dataset.jobs) : [];

  const link = (id, text) =>
    `<a class="shell-link${nav === id ? " active" : ""}">${text}</a>`;

  let pluginList;
  if (plugins === "none") pluginList = `<p class="shell-empty">None installed yet</p>`;
  else if (plugins === "off") pluginList = `<p class="shell-empty">None turned on</p>`;
  else pluginList = link("gmail", "De-Google Gmail");

  let activity;
  if (jobs.length === 0) {
    activity = `<div class="shell-activity"><div class="label">Activity</div><div class="mt-1">Nothing running</div></div>`;
  } else {
    const items = jobs
      .map(
        ([title, meta, pct]) =>
          `<div class="shell-job"><div>${title}</div><div class="progress"><span style="width:${pct}%"></span></div><div class="small muted">${meta}</div></div>`,
      )
      .join("");
    activity = `<div class="shell-activity busy"><div class="label">Activity · ${jobs.length} running</div>${items}</div>`;
  }

  const shell = document.createElement("aside");
  shell.className = "shell";
  shell.innerHTML = `
    <div class="shell-brand">Dealphabet</div>
    <div class="label">Plugins</div>
    ${pluginList}
    <div class="shell-gap"></div>
    ${link("catalog", "Catalog")}
    <div class="shell-spacer"></div>
    ${activity}
    ${link("settings", "Settings")}
    <p class="shell-note${body.dataset.aiOn !== undefined ? " on" : ""}">${ai}</p>`;
  body.prepend(shell);
})();
