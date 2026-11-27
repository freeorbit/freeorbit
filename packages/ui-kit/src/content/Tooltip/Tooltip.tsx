import { cloneElement, type CSSProperties, type ReactElement, useEffect, useId, useRef, useState } from "react";
import { createPortal } from "react-dom";

import styles from "./Tooltip.module.css";

/**
 * A short line shown above one piece on hover and on keyboard focus, such as
 * an icon-only button's name or a whole address (gap 32). The piece is told
 * the line describes it. With no text it shows no line, and keeps the same
 * wrapper, so a piece whose line comes and goes is never rebuilt and keeps
 * its focus (UI-024). The system's own `title` tip ignores the theme and the
 * keyboard, so it is not used.
 *
 * In the app the shown line is drawn on the page's top layer, placed from its
 * piece, so a scrolling list or a pane's edge never cuts it off. The line in
 * place stays for a page with no script, such as the gallery and the frames.
 */
export function Tooltip({
  text,
  place = "above",
  describes = true,
  children,
}: {
  text: string | null | undefined;
  /** `below` where there is no room above, as at the top of a page. */
  place?: "above" | "below";
  /**
   * False when the piece already carries the same words as its name, such as a
   * row's mark (D-DS-161): the line only shows, and is not read a second time.
   */
  describes?: boolean;
  children: ReactElement<{ "aria-describedby"?: string }>;
}) {
  const id = useId();
  const anchor = useRef<HTMLSpanElement>(null);
  const [spot, setSpot] = useState<CSSProperties | null>(null);

  // Place the line from its piece. A piece in the window's right half lines
  // the line up with its right edge, so it stays in view.
  function show() {
    const box = anchor.current?.getBoundingClientRect();
    if (!box) return;
    const right = box.left > window.innerWidth / 2;
    setSpot({
      left: right ? "auto" : box.left,
      right: right ? window.innerWidth - box.right : "auto",
      top: place === "below" ? `calc(${box.bottom}px + var(--space-1))` : "auto",
      bottom: place === "below" ? "auto" : `calc(${window.innerHeight - box.top}px + var(--space-1))`,
    });
  }

  // A shown line is placed once, so it closes when anything under it moves,
  // the list scrolls or the window resizes, and on Escape (MOD-341).
  useEffect(() => {
    if (!spot) return;
    const close = () => setSpot(null);
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
    };
    window.addEventListener("scroll", close, true);
    window.addEventListener("resize", close);
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("scroll", close, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("keydown", onKey);
    };
  }, [spot]);

  const tipClass = place === "below" ? `${styles.tip} ${styles.below}` : styles.tip;
  return (
    <span
      ref={anchor}
      className={spot ? `${styles.anchor} ${styles.lifted}` : styles.anchor}
      onMouseEnter={text ? show : undefined}
      onFocus={text ? show : undefined}
      onMouseLeave={() => setSpot(null)}
      onBlur={() => setSpot(null)}
    >
      {text && describes ? cloneElement(children, { "aria-describedby": id }) : children}
      {text && (
        <span id={id} role={describes ? "tooltip" : undefined} aria-hidden={describes ? undefined : true} className={tipClass}>
          {text}
        </span>
      )}
      {text &&
        spot &&
        createPortal(
          <span aria-hidden className={`${tipClass} ${styles.top}`} style={spot}>
            {text}
          </span>,
          document.body,
        )}
    </span>
  );
}
