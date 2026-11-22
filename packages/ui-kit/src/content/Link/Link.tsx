import type { AnchorHTMLAttributes } from "react";

import styles from "./Link.module.css";

export type LinkTone = "quiet" | "accent";

/**
 * The classes that draw a link, for a link the ui-kit cannot render itself,
 * such as the app router's own. Everything else uses `TextLink`.
 */
export function linkClass(tone: LinkTone = "quiet", className?: string): string {
  return [styles.link, tone === "accent" && styles.accent, className].filter(Boolean).join(" ");
}

/**
 * Words that go somewhere (gap 33): a path step, a job in the status bar, a
 * link inside a note. `quiet` is for the window's chrome and `accent` for
 * content. An action that goes nowhere is a text Button, not a link.
 */
export function TextLink({ tone = "quiet", className, ...rest }: { tone?: LinkTone } & AnchorHTMLAttributes<HTMLAnchorElement>) {
  return <a className={linkClass(tone, className)} {...rest} />;
}
