import styles from "./Switch.module.css";

/** A two-state control. The label is read out; the row next to it can say the same thing. */
export function Switch({
  checked,
  label,
  disabled,
  showState,
  onChange,
}: {
  checked: boolean;
  label: string;
  disabled?: boolean;
  /** Say On or Off after the track, so a settings row need not write it (MOD-364). */
  showState?: boolean;
  onChange: (checked: boolean) => void;
}) {
  const track = (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      className={checked ? `${styles.switch} ${styles.on}` : styles.switch}
      onClick={() => onChange(!checked)}
    >
      <span className={styles.knob} />
    </button>
  );
  if (!showState) return track;
  return (
    <span className={styles.withState}>
      {track}
      <span>{checked ? "On" : "Off"}</span>
    </span>
  );
}
