import { useCallback, useEffect, useState } from "react";

import { commands, errorText, unwrap, useAction, type ClaudeState } from "@freeorbit/plugin-client";
import { ErrorLine, GroupBox } from "@freeorbit/ui-kit";

import { ClaudeConnect } from "./ClaudeConnect.tsx";
import { ClaudeConnected } from "./ClaudeConnected.tsx";

// app-settings-ai-claude, app-settings-ai-claude-setup, app-confirm-claude, and
// app-confirm-claude-refused. APP-44: Claude is the one named cloud model. Its
// key goes to the keychain and never comes back; removing it keeps the spend.
export function ClaudeGroup() {
  const [state, setState] = useState<ClaudeState | null>(null);
  const action = useAction();
  const { busy, error, setError, run } = action;

  const load = useCallback(() => {
    unwrap(commands.claudeState()).then(setState, (err: unknown) => setError(errorText(err)));
  }, [setError]);
  useEffect(load, [load]);

  const remove = () => void run(async () => setState(await unwrap(commands.removeClaudeKey())));

  const shown = state?.spend.slice(0, 2) ?? [];

  if (!state) {
    return (
      <GroupBox title="Claude (Anthropic)" icon="assistant">
        <ErrorLine text={error} />
      </GroupBox>
    );
  }

  if (state.connected) return <ClaudeConnected shown={shown} busy={busy} error={error} onRemove={remove} />;
  return <ClaudeConnect shown={shown} action={action} onState={setState} />;
}
