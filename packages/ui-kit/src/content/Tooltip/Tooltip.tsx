import { cloneElement, type ReactElement, useId } from "react";

import styles from "./Tooltip.module.css";

/**
 * A short line shown above one piece on hover and on keyboard focus, such as
 * an icon-only button's name or a whole address (gap 32). The piece is told
 * the line describes it. With no text it shows no line, and keeps the same
 * wrapper, so a piece whose line comes and goes is never rebuilt and keeps
 * its focus (UI-024). The system's own `title` tip ignores the theme and the
 * keyboard, so it is not used.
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
  return (
    <span className={styles.anchor}>
      {text && describes ? cloneElement(children, { "aria-describedby": id }) : children}
      {text && (
        <span
          id={id}
          role={describes ? "tooltip" : undefined}
          aria-hidden={describes ? undefined : true}
          className={place === "below" ? `${styles.tip} ${styles.below}` : styles.tip}
        >
          {text}
        </span>
      )}
    </span>
  );
}
