import type { FoundService, Tell } from "@dealphabet/plugin-client";
import type { StatusState } from "@dealphabet/ui-kit";

import { stillToTell, tellStatus } from "./accounts/tellStatus.ts";

/** The Accounts block, worked out from the list and the people told (CS-STATUS). */
export interface AccountsPart {
  status: string;
  state: StatusState;
  services: string;
  servicesState: StatusState;
  tell: string;
  tellState: StatusState;
  done: boolean;
}

/** Whether everyone picked has been told, or the user said there is nobody. */
function everyoneTold(tell: Tell | null): boolean {
  if (!tell) return false;
  if (tell.nobody) return true;
  const picked = tell.people.filter((person) => person.picked);
  return picked.length > 0 && !picked.some(stillToTell);
}

/** The Accounts block from the scan's rows and the Tell tab. */
export function accountsPart(rows: FoundService[], scanned: boolean, tell: Tell | null): AccountsPart {
  const handled = rows.filter((row) => row.status !== "todo").length;
  const servicesDone = rows.length > 0 && handled === rows.length;
  const told = everyoneTold(tell);
  const label = tellStatus(tell) || "Not started";
  const started = handled > 0 || label !== "Not started";
  const done = servicesDone && told;
  return {
    status: done ? "Done" : started ? "In progress" : "Not started",
    state: done ? "done" : started ? "progress" : "none",
    services: scanned && rows.length > 0 ? `${handled} of ${rows.length}` : "After the scan",
    servicesState: servicesDone ? "done" : handled > 0 ? "progress" : "none",
    tell: label,
    tellState: told ? "done" : label === "Not started" ? "none" : "progress",
    done,
  };
}
