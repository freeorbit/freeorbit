import type { FoundReviewRow } from "@freeorbit/plugin-client";

/** One service in Review, with each of its found guides not checked yet (GM-40.1, D-GM-224). */
export interface ReviewService {
  organization: string;
  name: string;
  /** Its newest run, which it is listed under. */
  run: number;
  found: string;
  guides: FoundReviewRow[];
}

/** Review's guides as one row a service, under its newest run, in the order given (newest run first). */
export function byService(rows: FoundReviewRow[]): ReviewService[] {
  const out: ReviewService[] = [];
  const at = new Map<string, ReviewService>();
  for (const row of rows) {
    const seen = at.get(row.organization);
    if (seen) {
      seen.guides.push(row);
      continue;
    }
    const service = { organization: row.organization, name: row.name, run: row.run, found: row.found, guides: [row] };
    at.set(row.organization, service);
    out.push(service);
  }
  return out;
}

/** A service's row line: its tasks found, and any warning (GM-40.1). */
export function serviceLine(service: ReviewService): { tasks: string; warnings: string[] } {
  return {
    tasks: service.guides.map((guide) => guide.label).join(", "),
    warnings: service.guides.flatMap((guide) => (guide.warning ? [guide.warning] : [])),
  };
}
