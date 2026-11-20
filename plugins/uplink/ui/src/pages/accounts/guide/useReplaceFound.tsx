import { useState, type ReactNode } from "react";

import { commands, unwrap, type GuideTab, type OwnGuide, type ServiceGuide as Loaded } from "@freeorbit/plugin-client";
import { ConfirmDialog } from "@freeorbit/ui-kit";

/** A tab as the editor takes it, its found guide in place of the user's own (GM-38.2). */
export function seededFromFound(tab: GuideTab): GuideTab | undefined {
  if (!tab.found) return undefined;
  return { ...tab, own: { kind: "sections", sections: tab.found.sections, sources: tab.found.sources } };
}

/**
 * Saving an edited found guide as the user's own: Save makes it theirs and the
 * found copy goes (GM-38.2). On a tab where they already wrote a guide, it asks
 * first, then replaces it (GM-38.13). Returns the editor's `saveTo` and the
 * dialog to draw.
 */
export function useReplaceFound(
  organization: string,
  /** The tab's id: a built-in task's, or one the user added. */
  task: string,
  hasOwn: boolean,
  /** The line on what is left to go back to (UI-019). */
  kept: string,
  title: string,
): { saveTo: (guide: OwnGuide) => Promise<Loaded>; dialog: ReactNode } {
  const [replacing, setReplacing] = useState<null | (() => void)>(null);

  const saveTo = async (own: OwnGuide) => {
    const write = async () => {
      await unwrap(commands.uplinkSaveFoundGuide(organization, task, own));
      return unwrap(commands.uplinkServiceGuide(organization));
    };
    if (!hasOwn) return write();
    return new Promise<Loaded>((resolve, reject) => setReplacing(() => () => void write().then(resolve, reject)));
  };

  const dialog = replacing && (
    <ConfirmDialog
      title={`Replace your guide for ${title}?`}
      tone="primary"
      confirmLabel="Replace"
      cancelLabel="Keep mine"
      onConfirm={() => {
        const go = replacing;
        setReplacing(null);
        go();
      }}
      onCancel={() => setReplacing(null)}
    >
      <p>The found guide, with your edits, takes the place of the guide you wrote. What you wrote is deleted from this computer.</p>
      <p>{kept}</p>
    </ConfirmDialog>
  );

  return { saveTo, dialog };
}
