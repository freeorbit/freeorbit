import type { ButtonHTMLAttributes, ReactNode } from "react";

import styles from "./Button.module.css";

/**
 * One primary button for the expected action. Danger is only for delete.
 * Outline frames a secondary action in the accent. Text is an action drawn as
 * accent words with no frame, such as Edit guide. Plain is a muted one with no
 * frame, such as Remove beside a row (MOD-098).
 */
export type ButtonVariant = "primary" | "quiet" | "outline" | "text" | "plain" | "danger" | "dangerSolid";

/**
 * Normal is the frames' `.btn`, small is `.btn.small`, and square is the
 * frames' `.arrow`, for a one-glyph button with an aria-label. A button in
 * `Choices` takes the row's size.
 */
export type ButtonSize = "normal" | "small" | "square";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** One of a set of choices, drawn as the frames' `.btn.selected`, and read out as pressed. */
  pressed?: boolean;
  /** A long label, such as a link's, wraps inside the frame instead of running past it. */
  wrap?: boolean;
  /** A text button inside a sentence keeps an underline, as a link does (MOD-098). */
  inline?: boolean;
}

/** The app's button, in its plain, primary, outline, or danger look. An icon goes in its children, before or after the words. */
export function Button({
  variant = "quiet",
  size = "normal",
  pressed,
  wrap,
  inline,
  className,
  type = "button",
  ...rest
}: ButtonProps) {
  const classes = [
    styles.button,
    styles[variant],
    size !== "normal" && styles[size],
    pressed && styles.pressed,
    wrap && styles.wrap,
    inline && styles.inline,
    className,
  ]
    .filter(Boolean)
    .join(" ");
  return <button type={type} className={classes} aria-pressed={pressed} {...rest} />;
}

/** A row of choice buttons that wraps, such as a status picker: the frames' `.choices`. `tight` is the frames' `.choices.tight`. */
export function Choices({
  label,
  tight,
  className,
  children,
}: {
  label: string;
  tight?: boolean;
  className?: string;
  children: ReactNode;
}) {
  const classes = [styles.choices, tight && styles.tight, className].filter(Boolean).join(" ");
  return (
    <div className={classes} role="group" aria-label={label}>
      {children}
    </div>
  );
}
