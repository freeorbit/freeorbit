import { useEffect, useState, type ReactNode } from "react";

import { appWindow } from "@freeorbit/plugin-client";

import styles from "./WindowButtons.module.css";

type Glyph = "minimize" | "maximize" | "restore" | "close";

/** Each look's drawing on the 24px grid, as Ken accepted them (docs/design/pieces/shell.md, Title bar). */
const DRAWN: Record<"own" | "standard", Record<Glyph, ReactNode>> = {
  own: {
    minimize: <path d="M6.5 12h11" />,
    maximize: <rect x="6.5" y="6.5" width="11" height="11" rx="2.5" />,
    restore: (
      <>
        <rect x="6.5" y="9" width="8.5" height="8.5" rx="2" />
        <path d="M9.5 6.5h6A2.5 2.5 0 0 1 18 9v6" />
      </>
    ),
    close: <path d="m7 7 10 10M17 7 7 17" />,
  },
  standard: {
    minimize: <path d="m6.5 9.5 5.5 5.5 5.5-5.5" />,
    maximize: <path d="m6.5 14.5 5.5-5.5 5.5 5.5" />,
    restore: <path d="M12 6.5 17.5 12 12 17.5 6.5 12Z" />,
    close: <path d="m7 7 10 10M17 7 7 17" />,
  },
};

const STROKE = { own: "var(--icon-stroke)", standard: "1.5" };

function GlyphPair({ glyph }: { glyph: Glyph }) {
  return (
    <>
      {(["own", "standard"] as const).map((set) => (
        <svg
          key={set}
          className={`${styles.glyph} ${styles[set]}`}
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth={STROKE[set]}
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden
          focusable={false}
        >
          {DRAWN[set][glyph]}
        </svg>
      ))}
    </>
  );
}

/** What a drag area keeps for clicks, as Tauri's own drag script does. */
const CLICKABLE = "a, button, input, select, textarea, label, summary, [tabindex]:not([tabindex='-1']), [role=button], [role=link], [role=tab]";

/**
 * A right-click on a drag area opens the system's window menu, as a frame's
 * title bar does. A drag area is `data-tauri-drag-region="deep"`: anywhere in
 * it but a link or a control.
 */
function onContextMenu(event: MouseEvent) {
  const target = event.target;
  if (!(target instanceof Element) || !target.closest("[data-tauri-drag-region]") || target.closest(CLICKABLE)) return;
  event.preventDefault();
  void appWindow.menu();
}

/**
 * The window's own Minimize, Maximize or Restore, and Close, in its top right
 * corner, for a look that draws its own title bar (D-DS-173). The drag areas
 * are the sidebar's brand row and a page header, all but their links and
 * controls, marked `data-tauri-drag-region="deep"`; Tauri moves the window
 * from them, and maximizes it on a double-click.
 */
export function WindowButtons() {
  const [own, setOwn] = useState(false);
  useEffect(() => {
    // The window was made with its frame or without it, at launch (D-DS-173).
    appWindow
      .framed()
      .then((framed) => setOwn(!framed))
      .catch(() => setOwn(false));
  }, []);
  useEffect(() => {
    if (own) document.documentElement.dataset.titleBar = "own";
    else delete document.documentElement.dataset.titleBar;
  }, [own]);
  return own ? <Buttons /> : null;
}

function Buttons() {
  const [state, setState] = useState({ maximized: false, focused: true });
  useEffect(() => appWindow.watch(setState), []);
  useEffect(() => {
    document.addEventListener("contextmenu", onContextMenu);
    return () => document.removeEventListener("contextmenu", onContextMenu);
  }, []);

  const size = state.maximized ? "Restore" : "Maximize";
  return (
    <div className={state.focused ? styles.buttons : `${styles.buttons} ${styles.away}`} role="group" aria-label="Window">
      <button type="button" className={styles.button} aria-label="Minimize" title="Minimize" onClick={() => void appWindow.minimize()}>
        <GlyphPair glyph="minimize" />
      </button>
      <button type="button" className={styles.button} aria-label={size} title={size} onClick={() => void appWindow.toggleMaximize()}>
        <GlyphPair glyph={state.maximized ? "restore" : "maximize"} />
      </button>
      <button type="button" className={`${styles.button} ${styles.close}`} aria-label="Close" title="Close" onClick={() => void appWindow.close()}>
        <GlyphPair glyph="close" />
      </button>
    </div>
  );
}
