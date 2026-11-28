import { useState } from "react";

import { commands, unwrap, useLive, SETTINGS } from "@freeorbit/plugin-client";

import { SuggestDialog } from "./SuggestDialog.tsx";
import { type useChecklistActions } from "./useChecklistActions.ts";

/** Whether the assistant is on and Claude connected (GM-42.2). Both change
 * only in the app's settings, so they are read on its changes, not with each
 * job's progress, which read the keychain up to twice a second (PERF-091). A
 * failed read hides Suggest categories, and the rest of the page still shows. */
function useCanSuggest(): boolean {
  const [can, setCan] = useState(false);
  useLive(
    async () => {
      const app = await unwrap(commands.appState());
      return app.assistantOn && (await unwrap(commands.claudeState())).connected;
    },
    SETTINGS,
    { onData: setCan, onError: () => setCan(false) },
  );
  return can;
}

/** Suggest categories on the checklist: the tab row's button, while it can
 * run, and its confirmation once asked (GM-42.2, GM-42.3). */
export function useSuggestCategories(actions: ReturnType<typeof useChecklistActions>, onChecklist: boolean) {
  const canSuggest = useCanSuggest();
  const [asking, setAsking] = useState(false);
  const dialog = asking && (
    <SuggestDialog
      busy={actions.busy}
      error={actions.error}
      onCancel={() => setAsking(false)}
      onSuggest={(services) =>
        void actions.suggestCategories(services).then((started) => {
          if (started) setAsking(false);
        })
      }
    />
  );
  return { onSuggest: canSuggest && onChecklist ? () => setAsking(true) : undefined, dialog };
}
