import type { ButtonHTMLAttributes } from "react";

import styles from "./Button.module.css";

/** One primary button for the expected action. Danger is only for delete. */
export type ButtonVariant = "primary" | "quiet" | "danger" | "dangerSolid";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
}

/** The app's button, in its plain, primary, or danger look. */
export function Button({
  variant = "quiet",
  className,
  type = "button",
  ...rest
}: ButtonProps) {
  const classes = [styles.button, styles[variant], className].filter(Boolean).join(" ");
  return <button type={type} className={classes} {...rest} />;
}
