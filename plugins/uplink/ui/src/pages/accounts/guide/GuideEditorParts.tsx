import type { ReactNode } from "react";

import { Button, Segmented } from "@freeorbit/ui-kit";

import styles from "./GuideEditor.module.css";

/** What the editor writes: sections, or one note. */
export type EditMode = "sections" | "note";

/** The line beside the Sections and One note switch. */
export function leadLine(mode: EditMode, fromOurs: boolean): string {
  if (mode === "note") return "One note in place of sections, kept as you write it.";
  return fromOurs ? "Starts from our guide. Change, add, move, or remove sections." : "Change, add, move, or remove sections.";
}

/** The Sections and One note switch, with the line that says what the choice does. */
export function ModeRow({ mode, lead, onMode }: { mode: EditMode; lead: string; onMode: (mode: EditMode) => void }) {
  return (
    <div className={styles.mode}>
      <Segmented
        label="Kind of guide"
        options={[
          { value: "sections", label: "Sections" },
          { value: "note", label: "One note" },
        ]}
        value={mode}
        onChange={onMode}
      />
      <span className={styles.lead}>{lead}</span>
    </div>
  );
}

/** The footer's note: where what is being edited is kept, and what undoes it. */
export function keptLine(added: boolean | undefined, ours: boolean): string {
  if (added) return "Your task stays on this computer. Our four tasks stay as they are.";
  return ours ? "Yours stays on this computer. Use our guide brings ours back." : "Yours stays on this computer. Clear removes it.";
}

export type EditorFooter = { start?: ReactNode; note?: string; cancel?: string; beforeSave?: ReactNode; save?: string };

/** The editor's pinned footer: where the guide is kept, then Cancel and Save, or another flow's words and buttons. */
export function GuideFooter({
  footer,
  note,
  busy,
  onCancel,
  onSave,
}: {
  footer?: EditorFooter;
  note: string;
  busy: boolean;
  onCancel: () => void;
  onSave: () => void;
}) {
  return (
    <div className={styles.footer}>
      {footer?.start}
      <span className={styles.footnote}>{footer?.note ?? note}</span>
      <Button onClick={onCancel} disabled={busy}>
        {footer?.cancel ?? "Cancel"}
      </Button>
      {footer?.beforeSave}
      <Button variant="primary" onClick={onSave} disabled={busy}>
        {footer?.save ?? "Save"}
      </Button>
    </div>
  );
}
