import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  useAction,
  type ToolChoice,
  type ToolPermission,
  type ToolUseState,
} from "@dealphabet/plugin-client";
import { ErrorLine, InfoList, InfoRow, SectionLabel, Select } from "@dealphabet/ui-kit";

import styles from "./Catalog.module.css";
import { usesNote } from "./toolLines.ts";

const CHOICES: { value: ToolPermission; label: string }[] = [
  { value: "ask", label: "Ask each time" },
  { value: "allow", label: "Allow" },
  { value: "off", label: "Off" },
];

const keyOf = (choice: ToolChoice) => `${choice.server}\n${choice.tool}`;

// app-catalog-tools (APP-33). Each plugin has its own choice for each line.
export function ToolUses({ pluginId }: { pluginId: string }) {
  const [lines, setLines] = useState<ToolUseState[] | null>(null);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    unwrap(commands.pluginToolUses(pluginId))
      .then(setLines)
      .catch((err: unknown) => setError(errorText(err)));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pluginId]);

  if (!lines) return error ? <ErrorLine text={error} /> : <p className={styles.hint}>Checking your tool servers…</p>;
  if (lines.length === 0) return null;

  const change = (line: ToolUseState, permission: ToolPermission, choice: ToolChoice | null) =>
    void run(async () => {
      setLines(await unwrap(commands.setPluginToolUse(pluginId, line.id, permission, choice)));
    });

  return (
    <div className={styles.uses}>
      <SectionLabel>Tools it can use</SectionLabel>
      <InfoList variant="joined" label="Tools it can use">
        {lines.map((line) => (
          <InfoRow
            key={line.id}
            title={line.label}
            detail={`${line.sends} ${usesNote(line)}`}
            trailing={
              <span className={styles.lineMeta}>
                {line.options.length > 1 && (
                  <Select
                    label={`Tool for ${line.label}`}
                    placeholder="Pick a tool"
                    disabled={busy}
                    value={line.chosen ? keyOf(line.chosen) : ""}
                    options={line.options.map((option) => ({
                      value: keyOf(option),
                      label: option.tool,
                    }))}
                    onChange={(next) =>
                      change(
                        line,
                        line.permission,
                        line.options.find((option) => keyOf(option) === next) ?? null,
                      )
                    }
                  />
                )}
                <Select
                  label={line.label}
                  disabled={busy}
                  value={line.permission}
                  options={CHOICES}
                  onChange={(next) => change(line, next as ToolPermission, null)}
                />
              </span>
            }
          />
        ))}
      </InfoList>
      <ErrorLine text={error} />
    </div>
  );
}
