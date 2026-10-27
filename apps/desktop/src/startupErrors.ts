// Loaded as its own module before main.tsx, so an error that stops the app
// from mounting is shown in the window instead of a blank page.
function show(message: string) {
  const root = document.getElementById("root");
  if (!root || root.childElementCount > 0) return;
  const pre = document.createElement("pre");
  pre.setAttribute("role", "alert");
  pre.style.cssText = "margin:24px;white-space:pre-wrap;color:#d98a7e;font:13px monospace";
  pre.textContent = `Dealphabet could not start.\n\n${message}`;
  root.replaceChildren(pre);
}

window.addEventListener("error", (event) => {
  show(event.error instanceof Error ? (event.error.stack ?? event.error.message) : event.message);
});

window.addEventListener("unhandledrejection", (event) => {
  const reason: unknown = event.reason;
  show(reason instanceof Error ? (reason.stack ?? reason.message) : JSON.stringify(reason));
});
