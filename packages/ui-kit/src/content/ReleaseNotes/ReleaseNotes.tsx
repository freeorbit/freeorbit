import { insetClass } from "../../layout/Box/Box.tsx";
import { SectionLabel } from "../SectionLabel/SectionLabel.tsx";
import { notesSpans, readReleaseNotes } from "./releaseNotes.ts";
import styles from "./ReleaseNotes.module.css";

function Line({ text }: { text: string }) {
  return notesSpans(text).map((span, at) => (span.bold ? <strong key={at}>{span.text}</strong> : span.text));
}

/**
 * An update's release notes (CH-91), as the changelog writes them: the summary,
 * each heading as a section label, and its entries as a list, in the Inset
 * well. Long notes scroll inside it, and the box takes focus, so the arrow keys
 * scroll it. Nothing in the notes is read as HTML.
 */
export function ReleaseNotes({ notes, label = "Release notes" }: { notes: string; label?: string }) {
  return (
    <div className={insetClass(false, styles.notes)} role="region" aria-label={label} tabIndex={0}>
      {readReleaseNotes(notes).map((block, at) => {
        if (block.kind === "heading")
          return (
            <SectionLabel key={at} className={styles.heading}>
              {block.text}
            </SectionLabel>
          );
        if (block.kind === "list")
          return (
            <ul key={at} className={styles.list}>
              {block.items.map((item, n) => (
                <li key={n}>
                  <Line text={item} />
                </li>
              ))}
            </ul>
          );
        return (
          <p key={at} className={styles.paragraph}>
            <Line text={block.text} />
          </p>
        );
      })}
    </div>
  );
}
