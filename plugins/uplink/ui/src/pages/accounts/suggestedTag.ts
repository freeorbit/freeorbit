import type { FoundService } from "@freeorbit/plugin-client";

/** The tag on a checklist row while it is to do, such as "Unsubscribe suggested" (GM-34). Null with none. The name comes from Rust (MOD-089). */
export function suggestedTag(row: Pick<FoundService, "status" | "suggestedLabel">): string | null {
  if (row.status !== "todo" || !row.suggestedLabel) return null;
  return `${row.suggestedLabel} suggested`;
}
