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

const CHOICES: { value: ToolPermission; label: string }[] = [
  { value: "ask", label: "Ask each time" },
  { value: "allow", label: "Allow" },
  { value: "off", label: "Off" },
];

/** A server's host, as a line can say it in few words. */
function hostOf(server: string): string {
  try {
    return new URL(server).hostname;
  } catch {
    return server;
  }
}

const keyOf = (choice: ToolChoice) => `${choice.server}\n${choice.tool}`;

/** What the line uses now, in words. */
export function usesNote(line: ToolUseState): string {
  if (line.chosen) return `Uses ${line.chosen.tool} on ${hostOf(line.chosen.server)}.`;
  return line.options.length > 0 ? "Pick the tool to use." : "No tool on your servers fits.";
}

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

  if (!lines || lines.length === 0) return <ErrorLine text={error} />;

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
                  onChange={(next) => change(line, next as ToolPermission, line.chosen ?? null)}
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
