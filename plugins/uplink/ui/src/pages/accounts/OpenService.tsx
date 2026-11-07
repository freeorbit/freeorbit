import { useState } from "react";

import type { CategoryOption, FoundService } from "@freeorbit/plugin-client";
import { Pill, SectionLabel } from "@freeorbit/ui-kit";

import { subtitle } from "../../format.ts";
import { CategoryMenu } from "./ChecklistControls.tsx";
import { GuideEditor, type EditMode } from "./GuideEditor.tsx";
import { GuideActions, GuideView, TaskTabs, useServiceGuide, WhyLine } from "./ServiceGuide.tsx";
import styles from "./OpenService.module.css";

const STATUS_BUTTONS: { id: FoundService["status"]; label: string }[] = [
  { id: "todo", label: "To do" },
  { id: "done", label: "Changed the email" },
  { id: "unsubscribe", label: "Unsubscribed" },
  { id: "delete-account", label: "Delete account instead" },
  { id: "skipped", label: "Skip" },
];

/** The service open beside the checklist: why it is listed, its guide, and what the user did. */
export function OpenService({
  row,
  categories,
  busy,
  next,
  onCategory,
  onStatus,
  onNext,
  onRemove,
  onGuideChanged,
}: {
  row: FoundService;
  categories: CategoryOption[];
  busy: boolean;
  next?: FoundService;
  onCategory: (organization: string, categoryId: string) => void;
  onStatus: (organization: string, statusId: string) => void;
  onNext: () => void;
  onRemove: () => void;
  onGuideChanged: () => void;
}) {
  const guide = useServiceGuide(row, onGuideChanged);
  const [editing, setEditing] = useState<EditMode | null>(null);
  if (editing && guide.loaded && guide.tab) {
    return (
      <div>
        <div className={styles.detailHead}>
          <h2 className={styles.detailTitle}>{row.name}</h2>
          <Pill>{row.category}</Pill>
          <span className={styles.editing}>{guide.tab.added ? "Editing a task you added" : `Editing your ${guide.tab.label} guide`}</span>
        </div>
        <GuideEditor
          key={guide.tab.id}
          organization={row.organization}
          tab={guide.tab}
          start={editing}
          onCancel={() => setEditing(null)}
          onSaved={(saved) => {
            guide.saved(saved);
            setEditing(null);
          }}
        />
      </div>
    );
  }
  return (
    <div>
      <div className={styles.detailHead}>
        <h2 className={styles.detailTitle}>{row.name}</h2>
        <Pill>{row.category}</Pill>
        <CategoryMenu
          current={row.categoryId}
          categories={categories}
          busy={busy}
          onPick={(categoryId) => onCategory(row.organization, categoryId)}
        />
        <GuideActions state={guide} onEdit={setEditing} />
        {row.added && (
          <button type="button" className={styles.remove} disabled={busy} onClick={onRemove}>
            Remove
          </button>
        )}
      </div>
      <WhyLine row={row} facts={subtitle(row)} />
      <div className={styles.taskGuide}>
        <TaskTabs state={guide} onAdded={() => setEditing("sections")} />
        <GuideView state={guide} organization={row.organization} name={row.name} onEdit={setEditing} />
      </div>
      <StatusChoice
        name={row.name}
        current={row.status}
        busy={busy}
        next={next?.name}
        onPick={(statusId) => onStatus(row.organization, statusId)}
        onNext={onNext}
      />
    </div>
  );
}

/** "What did you do?": one pressed button for the service's status, and the way to the next service. */
function StatusChoice({
  name,
  current,
  busy,
  next,
  onPick,
  onNext,
}: {
  name: string;
  current: FoundService["status"];
  busy: boolean;
  next?: string;
  onPick: (statusId: string) => void;
  onNext: () => void;
}) {
  return (
    <div className={styles.statusBlock}>
      <SectionLabel>What did you do?</SectionLabel>
      <div className={styles.statusActions} role="group" aria-label={`What did you do with ${name}?`}>
        {STATUS_BUTTONS.map((status) => (
          <button
            key={status.id}
            type="button"
            className={styles.statusButton}
            aria-pressed={current === status.id}
            disabled={busy}
            onClick={() => {
              if (current !== status.id) onPick(status.id);
            }}
          >
            {status.label}
          </button>
        ))}
      </div>
      <div className={styles.statusFoot}>
        <p className={styles.statusNote}>Marking a status does not sign in to {name} or send mail.</p>
        {next && (
          <button type="button" className={styles.next} onClick={onNext}>
            Next: {next}
          </button>
        )}
      </div>
    </div>
  );
}
