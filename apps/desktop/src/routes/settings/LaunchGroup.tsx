import { commands, unwrap, type AppState, type LaunchWhenPaused } from "@freeorbit/plugin-client";
import { FormRow, GroupBox, Segmented } from "@freeorbit/ui-kit";

import { useAppState } from "../../app/appState.tsx";

const CHOICES: { value: LaunchWhenPaused; label: string }[] = [
  { value: "ask", label: "Ask me" },
  { value: "resume", label: "Resume" },
  { value: "catalog", label: "Go to the catalog" },
];

type Props = { busy: boolean; save: (action: () => Promise<AppState>) => Promise<boolean> };

// The Opening the app group on app-settings and app-settings-custom (APP-11.6,
// D-APP-092): what launch does with a paused move. Ask me is the default.
export function LaunchGroup({ busy, save }: Props) {
  const { state } = useAppState();
  return (
    <GroupBox title="Opening the app" icon="history">
      <FormRow label="When a move is paused" note="Your moves are kept either way.">
        <Segmented
          label="When a move is paused"
          options={CHOICES}
          value={state.launchWhenPaused}
          disabled={busy}
          onChange={(value) => void save(() => unwrap(commands.setLaunchWhenPaused(value)))}
        />
      </FormRow>
    </GroupBox>
  );
}
