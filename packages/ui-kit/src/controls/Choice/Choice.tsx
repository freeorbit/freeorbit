import { type InputHTMLAttributes, type ReactNode, useEffect, useRef } from "react";

import styles from "./Choice.module.css";

type BoxProps = Omit<InputHTMLAttributes<HTMLInputElement>, "type" | "children">;

/**
 * A tick box, the frames' `.box-check`: the real checkbox stays for the keyboard
 * and screen readers, drawn over by the tick. Its words go in `children`; with
 * none, it sits in a row whose own label holds it. `mixed` is the head of a
 * list with some rows ticked: a dash, read out as mixed (D-DS-068). A click on
 * it changes it as any tick box, so the list's head ticks every row.
 */
export function Checkbox({ children, className, mixed = false, ...rest }: BoxProps & { children?: ReactNode; mixed?: boolean }) {
  const input = useRef<HTMLInputElement>(null);
  // The browser has no attribute for it: the mixed state is set on the element.
  useEffect(() => {
    if (input.current) input.current.indeterminate = mixed;
  }, [mixed]);
  const mark = (
    <>
      <input ref={input} type="checkbox" className={styles.native} {...rest} />
      <span className={styles.box} aria-hidden="true" />
    </>
  );
  return <Choice mark={mark} disabled={rest.disabled} className={className}>{children}</Choice>;
}

/**
 * The control with its words in a label, or, with no words, the control alone,
 * for a row whose own label holds it, such as a person in a list.
 */
function Choice({ mark, disabled, className, children }: { mark: ReactNode; disabled?: boolean; className?: string; children?: ReactNode }) {
  const classes = [styles.choice, disabled && styles.disabled, className].filter(Boolean).join(" ");
  if (children === undefined) return <span className={classes}>{mark}</span>;
  return (
    <label className={classes}>
      {mark}
      <span className={styles.words}>{children}</span>
    </label>
  );
}

/** A round pick of one in a group, the frames' `.radio`. Give each of a group the same `name`. */
export function Radio({ children, className, ...rest }: BoxProps & { children?: ReactNode }) {
  const mark = (
    <>
      <input type="radio" className={styles.native} {...rest} />
      <span className={styles.dot} aria-hidden="true" />
    </>
  );
  return <Choice mark={mark} disabled={rest.disabled} className={className}>{children}</Choice>;
}

/**
 * A framed card that is one pick of a group, the frames' `.provider`: a radio,
 * its title on the first line, and what it holds under it. The picked card
 * takes the accent frame and tint.
 */
export function OptionCard({
  name,
  value,
  checked,
  disabled,
  quiet = false,
  title,
  detail,
  children,
  onPick,
}: {
  name: string;
  value: string;
  checked: boolean;
  disabled?: boolean;
  /** No frame until picked, then the accent line with no tint, on the page's ground (UI-048). */
  quiet?: boolean;
  title: ReactNode;
  /** A short line beside the title, such as "Privacy, wider ecosystem". */
  detail?: ReactNode;
  children?: ReactNode;
  onPick: (value: string) => void;
}) {
  return (
    <label className={[styles.card, quiet && styles.quietCard, checked && styles.picked, disabled && styles.disabled].filter(Boolean).join(" ")}>
      <span className={styles.cardHead}>
        <input
          type="radio"
          className={styles.native}
          name={name}
          value={value}
          checked={checked}
          disabled={disabled}
          onChange={() => onPick(value)}
        />
        <span className={styles.dot} aria-hidden="true" />
        <span className={styles.cardTitle}>{title}</span>
        {detail && <span className={styles.cardDetail}>{detail}</span>}
      </span>
      {children && <span className={styles.cardBody}>{children}</span>}
    </label>
  );
}

/**
 * Joined buttons for a pick of one among a few, the frames' `.seg`, such as
 * Light and Dark. Each option is pressed or not.
 */
export function Segmented<T extends string>({
  label,
  options,
  value,
  disabled,
  onChange,
}: {
  label: string;
  options: { value: T; label: ReactNode }[];
  /** Null when none is picked yet. */
  value: T | null;
  disabled?: boolean;
  onChange: (value: T) => void;
}) {
  return (
    <span className={styles.seg} role="group" aria-label={label}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          className={styles.segItem}
          aria-pressed={option.value === value}
          disabled={disabled}
          onClick={() => option.value !== value && onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </span>
  );
}
