import type { CategorySource, FoundService, GuideState, TaskId } from "@freeorbit/plugin-client";
import type { IconName, IconTone } from "@freeorbit/ui-kit";

export type Mark = { name: IconName; tone?: IconTone; label: string };

/** A row's guide, as its mark (D-DS-151, D-DS-153). Ours is green, waiting for a check is orange.
 *  A row its unsubscribe link covers is not a gap, so it has no mark (D-GM-238). */
const GUIDE: Record<GuideState, Mark | null> = {
  ours: { name: "guideOurs", tone: "done", label: "Our guide" },
  yours: { name: "guideYours", label: "Your own guide" },
  found: { name: "guideFound", tone: "waiting", label: "A guide was found, not checked yet" },
  flagged: { name: "guideFlagged", tone: "waiting", label: "Guide flagged as wrong" },
  none: { name: "guideNone", tone: "muted", label: "No guide yet" },
  unsubscribe: null,
};

/** Where a row's category came from (GM-14.10). Unsorted has no mark. */
const SOURCE: Record<Exclude<CategorySource, "none">, Mark> = {
  list: { name: "sourceList", tone: "done", label: "Category from our list" },
  mail: { name: "sourceMail", tone: "muted", label: "Category from your mail" },
  you: { name: "sourceYou", label: "Category set by you" },
  // Marked until you confirm it or move the service (GM-42.6).
  assistant: { name: "assistant", tone: "waiting", label: "Category suggested by the assistant" },
};

/** A suggested task, shown only when it differs from the category's own (D-DS-152). */
const TASK: Partial<Record<TaskId, Mark>> = {
  "change-email": { name: "taskChangeEmail", label: "Change email suggested" },
  unsubscribe: { name: "taskUnsubscribe", label: "Unsubscribe suggested" },
  "delete-account": { name: "taskDeleteAccount", tone: "failed", label: "Delete account suggested" },
};

/** The task a category suggests on its own: Unsubscribe for Newsletters, else Change email. */
function categoryTask(categoryId: string): TaskId {
  return categoryId === "newsletters" ? "unsubscribe" : "change-email";
}

/** A row's marks, in the order the legend reads them: a differing task, the guide, the category's source. */
export function rowMarks(row: Pick<FoundService, "guide" | "categorySource" | "suggested" | "categoryId" | "status" | "added">): Mark[] {
  const marks: Mark[] = [];
  const task = row.status === "todo" && row.suggested && row.suggested !== categoryTask(row.categoryId) ? TASK[row.suggested] : undefined;
  if (task) marks.push(task);
  const guide = GUIDE[row.guide];
  if (!row.added && guide) marks.push(guide);
  if (row.categorySource !== "none") marks.push(SOURCE[row.categorySource]);
  return marks;
}
