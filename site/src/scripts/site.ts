// The site's one script: the theme toggle, calm reveals, the steps lighting up,
// the hero loop, and the download button for the visitor's system. It talks to
// nothing but this site.

import { latestRelease } from "../links.ts";
import { feedVersion, installerFrom, type System } from "./feed.ts";

const reduced = matchMedia("(prefers-reduced-motion: reduce)");
const root = document.documentElement;

// The theme toggle ----------------------------------------------------------

function showTheme() {
  const light = root.dataset.theme === "light";
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-theme-toggle]")) {
    button.hidden = false;
    button.setAttribute("aria-label", light ? "Switch to dark theme" : "Switch to light theme");
    button.querySelector<HTMLElement>('[data-when="dark"]')!.hidden = light;
    button.querySelector<HTMLElement>('[data-when="light"]')!.hidden = !light;
  }
}

for (const button of document.querySelectorAll<HTMLButtonElement>("[data-theme-toggle]")) {
  button.addEventListener("click", () => {
    const next = root.dataset.theme === "light" ? "dark" : "light";
    root.dataset.theme = next;
    try {
      localStorage.setItem("theme", next);
    } catch {
      // A browser that keeps nothing still switches for this page.
    }
    showTheme();
  });
}
showTheme();

// Calm reveals, and the steps lighting up as they scroll in ----------------

if (!reduced.matches && "IntersectionObserver" in window) {
  const seen = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        entry.target.classList.add("is-in", "is-lit");
        seen.unobserve(entry.target);
      }
    },
    { rootMargin: "0px 0px -15% 0px" },
  );
  for (const el of document.querySelectorAll(".reveal, .step")) seen.observe(el);
} else {
  for (const el of document.querySelectorAll(".reveal, .step")) el.classList.add("is-in", "is-lit");
}

// Clips: each plays only in view, never with reduced motion ---------------

for (const frame of document.querySelectorAll<HTMLElement>(".window:has([data-loop])")) {
  const videos = [...frame.querySelectorAll<HTMLVideoElement>("[data-loop]")];
  const toggle = frame.querySelector<HTMLButtonElement>("[data-loop-toggle]");
  let paused = reduced.matches;
  const inView = new Set<HTMLVideoElement>();

  const showButton = () => {
    if (!toggle) return;
    toggle.hidden = reduced.matches;
    toggle.setAttribute("aria-label", paused ? "Play the video" : "Pause the video");
    toggle.querySelector<HTMLElement>('[data-when="playing"]')!.hidden = paused;
    toggle.querySelector<HTMLElement>('[data-when="paused"]')!.hidden = !paused;
  };

  // Nothing loads until a clip nears the window, so a clip below the fold, or
  // one the theme hides, costs the first view nothing (PERF-093).
  if ("IntersectionObserver" in window) {
    const near = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          if (!e.isIntersecting) continue;
          const video = e.target as HTMLVideoElement;
          if (video.preload === "none") video.preload = "metadata";
          near.unobserve(video);
        }
      },
      { rootMargin: "400px 0px" },
    );
    for (const video of videos) near.observe(video);
  }

  // A clip hidden by the theme is never in view, so only the shown one plays.
  const update = () => {
    for (const video of videos) {
      if (inView.has(video) && !paused && !reduced.matches) void video.play().catch(() => undefined);
      else video.pause();
    }
  };

  if ("IntersectionObserver" in window) {
    const watch = new IntersectionObserver((entries) => {
      for (const e of entries) {
        const video = e.target as HTMLVideoElement;
        if (e.isIntersecting) inView.add(video);
        else inView.delete(video);
      }
      update();
    });
    for (const video of videos) watch.observe(video);
  }

  toggle?.addEventListener("click", () => {
    paused = !paused;
    showButton();
    update();
  });
  reduced.addEventListener("change", () => {
    paused = reduced.matches;
    showButton();
    update();
  });
  showButton();
}

// The download button for the visitor's system -----------------------------

function system(): System | null {
  const nav = navigator as Navigator & { userAgentData?: { platform?: string; mobile?: boolean } };
  const agent = navigator.userAgent.toLowerCase();
  if (nav.userAgentData?.mobile || /android|iphone|ipad/.test(agent)) return null;
  const platform = (nav.userAgentData?.platform || agent).toLowerCase();
  if (platform.includes("win")) return "windows";
  if (platform.includes("linux") || platform.includes("x11")) return "linux";
  return null;
}

const NAMES: Record<System, string> = { linux: "Linux", windows: "Windows" };

async function readFeed(): Promise<unknown> {
  try {
    const res = await fetch("/app/latest.json", { cache: "no-cache" });
    return res.ok ? await res.json() : null;
  } catch {
    return null;
  }
}

async function setUpDownloads() {
  const buttons = document.querySelectorAll<HTMLAnchorElement>("[data-download]");
  const perSystem = document.querySelectorAll<HTMLAnchorElement>("[data-download-for]");
  const version = document.querySelector<HTMLElement>("[data-version]");
  const sys = system();

  for (const b of buttons) {
    if (sys) {
      b.textContent = `Download for ${NAMES[sys]}`;
      b.href = latestRelease;
    } else {
      b.textContent = "Download for Linux or Windows";
    }
  }
  if (!buttons.length && !perSystem.length) return;

  // No feed yet: every button stays on the latest release's page.
  const feed = await readFeed();
  if (!feed) return;
  if (sys) {
    const url = installerFrom(feed, sys);
    if (url) for (const b of buttons) b.href = url;
  }
  for (const b of perSystem) {
    const url = installerFrom(feed, b.dataset.downloadFor as System);
    if (url) b.href = url;
  }
  const v = feedVersion(feed);
  if (version && v) {
    version.textContent = `The latest version is ${v}.`;
    version.hidden = false;
  }
}
void setUpDownloads();

// The tour: the arrow keys follow Back and Next, outside a text field ------

/** Whether keys pressed here are typing: a text input, a text area, a select, or an editable element (CMT-101). */
function typing(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement) return true;
  return target instanceof HTMLInputElement && !["button", "checkbox", "radio", "range", "submit", "reset"].includes(target.type);
}

for (const tour of document.querySelectorAll<HTMLElement>("[data-tour]")) {
  document.addEventListener("keydown", (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey || typing(event.target)) return;
    const which = event.key === "ArrowRight" ? "next" : event.key === "ArrowLeft" ? "back" : null;
    if (!which) return;
    const shown = tour.querySelector(".tour-step:target") ?? tour.querySelector(".tour-step");
    const link = shown?.querySelector<HTMLAnchorElement>(`[data-tour-${which}]`);
    if (!link) return;
    event.preventDefault();
    link.click();
  });
}
