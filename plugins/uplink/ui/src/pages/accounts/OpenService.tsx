import { useState } from "react";

import type { CategoryOption, CategorySource, FoundService } from "@freeorbit/plugin-client";
import { Button, Choices, Icon, Pill, PinnedFoot, SectionLabel } from "@freeorbit/ui-kit";

import { subtitle } from "../../text/format.ts";
import { CategoryMenu } from "./checklist/ChecklistControls.tsx";
import { GuideEditor, type EditMode } from "./guide/GuideEditor.tsx";
import { GuideActions, GuideView, MergedRow, TaskTabs, UpdatedNote, useServiceGuide, WhyLine } from "./guide/ServiceGuide.tsx";
import styles from "./OpenService.module.css";

/** Where the category came from, in words beside its pill (GM-14.10). */
const SOURCE_WORDS: Record<CategorySource, string | null> = {
  list: "From our list",
  mail: "From your mail",
  you: "Set by you",
  assistant: "Suggested by the assistant",
  none: null,
};

const STATUS_BUTTONS: { id: FoundService["status"]; label: string }[] = [
  { id: "todo", label: "To do" },
  { id: "done", label: "Changed the email" },
  { id: "unsubscribe", label: "Unsubscribed" },
  { id: "delete-account", label: "Delete account instead" },
  { id: "skipped", label: "Skip" },
];

/**
 * What the open service can do to its row, passed whole from the page, so a
 * new action is one field here and one at the page (MOD-337).
 */
export type OpenServiceActions = {
  setCategory: (organization: string, categoryId: string) => void;
  setStatus: (organization: string, statusId: string) => void;
  /** Split a row of one company back into its parts (GM-43.4). */
  split: (organization: string) => void;
  /** Make the assistant's suggestion the user's own, or with none named every one still marked (GM-42.11, GM-42.12). */
  confirm: (organization?: string) => void;
  guideChanged: () => void;
};

/** The service open beside the checklist: why it is listed, its guide, and what the user did. */
export function OpenService({
  row,
  categories,
  busy,
  next,
  actions,
  onNext,
  onRemove,
}: {
  row: FoundService;
  categories: CategoryOption[];
  busy: boolean;
  next?: FoundService;
  actions: OpenServiceActions;
  onNext: () => void;
  onRemove: () => void;
}) {
  const guide = useServiceGuide(row, actions.guideChanged);
  const [editing, setEditing] = useState<EditMode | null>(null);
  if (editing && guide.loaded && guide.tab) {
    return (
      <div className={styles.editingPane}>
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
    <PinnedFoot
      foot={
        <StatusChoice
          name={row.name}
          current={row.status}
          busy={busy}
          next={next?.name}
          onPick={(statusId) => actions.setStatus(row.organization, statusId)}
          onNext={onNext}
        />
      }
    >
      <div className={styles.detailHead}>
        <h2 className={styles.detailTitle}>{row.name}</h2>
        <Pill>{row.category}</Pill>
        {row.categorySource === "assistant" && <Icon name="assistant" tone="waiting" size="small" />}
        {SOURCE_WORDS[row.categorySource] && <span className={styles.source}>{SOURCE_WORDS[row.categorySource]}</span>}
        {row.categorySource === "assistant" && (
          <Button variant="text" size="small" disabled={busy} onClick={() => actions.confirm(row.organization)}>
            Confirm
          </Button>
        )}
        <CategoryMenu
          current={row.categoryId}
          categories={categories}
          busy={busy}
          onPick={(categoryId) => actions.setCategory(row.organization, categoryId)}
        />
        <GuideActions state={guide} onEdit={setEditing} />
        {row.added && (
          <Button size="small" className={styles.remove} disabled={busy} onClick={onRemove}>
            Remove
          </Button>
        )}
      </div>
      <WhyLine row={row} facts={subtitle(row)} />
      {row.parts.length > 1 && (
        <MergedRow parts={row.parts.length} busy={busy} onSplit={() => actions.split(row.organization)} />
      )}
      <UpdatedNote state={guide} />
      <TaskTabs state={guide} onAdded={() => setEditing("sections")}>
        <GuideView state={guide} organization={row.organization} name={row.name} onEdit={setEditing} />
      </TaskTabs>
    </PinnedFoot>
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
  // Compact in a narrow pane, such as beside the assistant, so the buttons stay in view (Q-106).
  return (
    <div className={styles.statusBox}>
      <SectionLabel>What did you do?</SectionLabel>
      <Choices label={`What did you do with ${name}?`}>
        {STATUS_BUTTONS.map((status) => (
          <Button
            key={status.id}
            pressed={current === status.id}
            disabled={busy}
            onClick={() => {
              if (current !== status.id) onPick(status.id);
            }}
          >
            {status.label}
          </Button>
        ))}
      </Choices>
      <div className={styles.statusFoot}>
        <p className={styles.statusNote}>Marking a status does not sign in to {name} or send mail.</p>
        {next && (
          <Button onClick={onNext}>
            Next: {next}
            <Icon name="next" size="small" />
          </Button>
        )}
      </div>
    </div>
  );
}
