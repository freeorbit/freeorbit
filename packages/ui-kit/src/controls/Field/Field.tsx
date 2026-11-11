import { forwardRef, type InputHTMLAttributes, type TextareaHTMLAttributes } from "react";

import styles from "./Field.module.css";

/** Size: normal is the frames' `.field`; small fits a toolbar or a row. */
export type FieldSize = "normal" | "small";

function classes(...names: (string | false | undefined)[]) {
  return names.filter(Boolean).join(" ");
}

export interface TextFieldProps extends Omit<InputHTMLAttributes<HTMLInputElement>, "size"> {
  size?: FieldSize;
  /** The value was refused: the frame shows it, and the page says why beside it. */
  invalid?: boolean;
}

/** A one-line text field, the frames' `.field`. A label goes beside it, or `aria-label`. */
export const TextField = forwardRef<HTMLInputElement, TextFieldProps>(function TextField(
  { size = "normal", invalid, className, type = "text", ...rest },
  ref,
) {
  return (
    <input
      ref={ref}
      type={type}
      aria-invalid={invalid || undefined}
      className={classes(styles.field, size === "small" && styles.small, invalid && styles.invalid, className)}
      {...rest}
    />
  );
});

export interface TextAreaProps extends TextareaHTMLAttributes<HTMLTextAreaElement> {
  /** `letter` is the frames' `.field.letter`: a taller box for a letter or a message. */
  look?: "area" | "letter";
  invalid?: boolean;
}

/** A text box of several lines, the frames' `.field.area`. */
export const TextArea = forwardRef<HTMLTextAreaElement, TextAreaProps>(function TextArea(
  { look = "area", invalid, className, ...rest },
  ref,
) {
  return (
    <textarea
      ref={ref}
      aria-invalid={invalid || undefined}
      className={classes(styles.field, styles[look], invalid && styles.invalid, className)}
      {...rest}
    />
  );
});
