/** A count with thousands separators, the same on every machine. */
export function grouped(n: number): string {
  return n.toLocaleString("en-US");
}

/** A count and its noun: "1 step", "1,204 messages". */
export function counted(n: number, one: string, many: string): string {
  return `${grouped(n)} ${n === 1 ? one : many}`;
}

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** `2026-11-02` as "2 Nov 2026", the same on every machine. */
export function shortDate(day: string): string {
  const [year, month, date] = day.split("-").map(Number);
  return `${date} ${MONTHS[(month ?? 1) - 1]} ${year}`;
}
