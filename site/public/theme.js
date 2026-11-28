// Sets the theme before the page paints: the visitor's own choice, kept only in
// this browser, or else the system's. It runs from a file so the page's content
// security policy needs no inline script.
(function () {
  var saved = null;
  try {
    saved = localStorage.getItem("theme");
  } catch (e) {}
  var light = saved ? saved === "light" : matchMedia("(prefers-color-scheme: light)").matches;
  document.documentElement.dataset.theme = light ? "light" : "dark";
  document.documentElement.classList.add("js");
})();
