/** A count with thousands separators, the same on every machine. */
export function grouped(n: number): string {
  return n.toLocaleString("en-US");
}

/** A count and its noun: "1 step", "1,204 messages". */
export function counted(n: number, one: string, many: string): string {
  return `${grouped(n)} ${n === 1 ? one : many}`;
}
