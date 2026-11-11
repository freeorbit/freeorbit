import type {
  AccountRequest,
  AiAction,
  HandoverKind,
  HostRequest_Serialize,
  Manifest_Serialize,
  ToolUse,
} from "@freeorbit/plugin-client";

/** One line of "what it will use", built from any plugin manifest (APP-04). */
export interface PermissionLine {
  /** `account:<id>`, `host:<id>`, `storage:<index>`, `hands-over:<kind>`, `takes:<kind>`, `ai:<id>`, or `tool:<id>`. */
  id: string;
  title: string;
  detail?: string;
  trailing: string;
  /** Optional lines can be declined and the plugin still installs. */
  optional: boolean;
}

/** Every line of a manifest, in the order the prompt shows them. */
export function permissionLines(manifest: Manifest_Serialize): PermissionLine[] {
  return [
    ...manifest.accounts.map(accountLine),
    ...manifest.hosts.map(hostLine),
    ...manifest.storage.map(storageLine),
    ...(manifest.hands_over ?? []).map((kind) => handoverLine("hands-over", kind)),
    ...(manifest.takes ?? []).map((kind) => handoverLine("takes", kind)),
    ...manifest.ai_actions.map(aiLine),
    ...manifest.tool_uses.map(toolLine),
  ];
}

function accountLine(account: AccountRequest): PermissionLine {
  const readOnly = account.access === "read-only";
  return {
    id: `account:${account.id}`,
    title: account.label,
    detail: readOnly
      ? "Read-only. Nothing is changed without its own confirm."
      : "The plugin can add and change what this account holds.",
    trailing: readOnly ? "Read-only" : "Can change",
    optional: false,
  };
}

function hostLine(host: HostRequest_Serialize): PermissionLine {
  if (host.user_entered) {
    return {
      id: `host:${host.id}`,
      title: host.reason,
      detail: "You type this address in. It is approved then.",
      trailing: "When you enter it",
      optional: false,
    };
  }
  return {
    id: `host:${host.id}`,
    title: host.reason,
    trailing: host.host ?? "Network",
    optional: false,
  };
}

function storageLine(text: string, index: number): PermissionLine {
  return {
    id: `storage:${index}`,
    title: text,
    trailing: "Local",
    optional: false,
  };
}

/** A list it can hand to, or take from, another plugin. Only what you approve goes (APP-37). */
function handoverLine(way: "hands-over" | "takes", kind: HandoverKind): PermissionLine {
  return {
    id: `${way}:${kind.kind}`,
    title: kind.label,
    detail:
      way === "hands-over"
        ? "You see each item before it goes, and nothing goes until you approve. It stays on this computer."
        : "Only what you approve in the other plugin arrives. It stays on this computer.",
    trailing: "Local",
    optional: false,
  };
}

function toolLine(use: ToolUse): PermissionLine {
  return {
    id: `tool:${use.id}`,
    title: use.label,
    detail: `${use.sends} It asks each time, through a tool server you connect.`,
    trailing: "Optional",
    optional: true,
  };
}

function aiLine(tool: AiAction): PermissionLine {
  return {
    id: `ai:${tool.id}`,
    title: tool.label,
    detail: "Only if you turn the assistant on.",
    trailing: "Optional",
    optional: true,
  };
}
