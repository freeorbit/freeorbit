import { useEffect, useState } from "react";

import { appWindow } from "@freeorbit/plugin-client";
import { WindowGlyph } from "@freeorbit/ui-kit";

import styles from "./WindowButtons.module.css";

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
        <WindowGlyph name="minimize" />
      </button>
      <button type="button" className={styles.button} aria-label={size} title={size} onClick={() => void appWindow.toggleMaximize()}>
        <WindowGlyph name={state.maximized ? "restore" : "maximize"} />
      </button>
      <button type="button" className={`${styles.button} ${styles.close}`} aria-label="Close" title="Close" onClick={() => void appWindow.close()}>
        <WindowGlyph name="close" />
      </button>
    </div>
  );
}
