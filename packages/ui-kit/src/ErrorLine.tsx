import styles from "./ErrorLine.module.css";

/** What went wrong, announced as it appears. Shows nothing when there is no text. */
export function ErrorLine({ text, className }: { text: string | null | undefined; className?: string }) {
  if (!text) return null;
  return (
    <p role="alert" className={className ? `${styles.line} ${className}` : styles.line}>
      {text}
    </p>
  );
}
