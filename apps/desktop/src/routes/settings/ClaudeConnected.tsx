import type { MonthSpend } from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, GroupBox, Status } from "@freeorbit/ui-kit";

import { SpendRow } from "./ClaudeSpend.tsx";
import styles from "./Settings.module.css";

type Props = { shown: MonthSpend[]; busy: boolean; error: string | null; onRemove: () => void };

/** Claude's group once a key is saved: the model, the key with Remove, the web tools, and the spend. */
export function ClaudeConnected({ shown, busy, error, onRemove }: Props) {
  return (
    <GroupBox title="Claude (Anthropic)" icon="assistant" tag={<Status state="done">Connected</Status>}>
      <FormRow label="Model" note="One fixed model. It is in the Model list above and in each plugin's assistant panel.">
        <span className={styles.plainValue}>Claude Sonnet 5.5</span>
      </FormRow>
      <FormRow label="API key" note="Never shown again. Removing it leaves every plugin's data, and the guides already found, as they were.">
        <div className={styles.buttons}>
          <Status state="done">Saved in your keychain</Status>
          <Button size="small" disabled={busy} onClick={onRemove} aria-label="Remove Claude key">
            Remove
          </Button>
        </div>
      </FormRow>
      <FormRow
        label="Web tools"
        note="Only a plugin's own buttons use them, such as Uplink's Guides tab, never chat. Claude picks the searches and pages. Each plugin's choice is on its page in the Catalog."
      >
        <span className={styles.plainValue}>Search the web and read pages, at Anthropic</span>
      </FormRow>
      <SpendRow shown={shown} removed={false} />
      <ErrorLine text={error} />
    </GroupBox>
  );
}
