import type { EventKind, Periods, RequestView, SentBy, Status } from "@freeorbit/plugin-client";

import { dayMonth, shortDate } from "../../../text/dates.ts";
import { counted } from "@freeorbit/ui-kit/format";

// The words on the Wait screens, built from the law's own periods (DR-09 to
// DR-11), so a law with other periods says its own numbers.

const NUMBERS = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];

/** "one month", "two months". */
export function monthWords(count: number): string {
  const number = NUMBERS[count] ?? String(count);
  return `${number} ${count === 1 ? "month" : "months"}`;
}

/** "two more months". */
export function moreMonthWords(count: number): string {
  return monthWords(count).replace(/ (months?)$/, " more $1");
}

/** How a letter went, as a sentence says it. */
export function wayWords(by: SentBy | null | undefined): string {
  return by === "post" ? "by post" : by === "form" ? "through their web form" : "by email";
}

/** Whole days from one `YYYY-MM-DD` to another. */
export function daysBetween(from: string, to: string): number {
  return Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000);
}

/** The rule as the due box says it: "One month from the day they got it, or the next working day." (DR-09.1) */
export function dueRuleLine(periods: Periods | null | undefined): string {
  if (!periods) return "A request kept by hand has no due date.";
  const words = monthWords(periods.months);
  return `${words.charAt(0).toUpperCase()}${words.slice(1)} from the day they got it, or the next working day.`;
}

/** When the letter went and when the company got it, as the due box says it. */
export function gotLine(view: RequestView): string {
  const line = view.deadline;
  if (!line || !view.sentOn) return "";
  const sent = `Sent ${dayMonth(view.sentOn)} ${wayWords(view.sentBy)}`;
  if (line.receivedIsGuess) return `${sent}. It should have arrived by ${dayMonth(line.received)}, a guess.`;
  if (line.received === view.sentOn) return `${sent}, so they got it that day.`;
  return `${sent}. They got it on ${dayMonth(line.received)}.`;
}

/** The due box's second column, "Left 14 days" or "Late 6 days", while the company owes an answer. */
export function dueCount(view: RequestView, today: string): { label: "Left" | "Late"; value: string } | null {
  const due = view.deadline?.due;
  if (!due || !view.owesAnswer) return null;
  if (view.lateDays) return { label: "Late", value: counted(view.lateDays, "day", "days") };
  const days = daysBetween(today, due);
  return { label: "Left", value: days <= 0 ? "due today" : counted(days, "day", "days") };
}

/** Which marks each status offers, as the Wait frames show them (DR-10). */
export function marksFor(status: Status): EventKind[] {
  switch (status) {
    case "extended":
      return ["answered", "refused", "id-asked"];
    case "acknowledged":
      return ["id-asked", "extended", "answered", "refused"];
    case "refused":
      return ["answered"];
    default:
      return ["acknowledged", "id-asked", "extended", "answered", "refused"];
  }
}

/** The help on a waiting request. */
export function deadlineHelp(name: string, periods: Periods | null | undefined): string {
  if (!periods) return `No due date is worked out for a request kept by hand. You can still mark what ${name} does.`;
  // Downlink moves a weekend, not a public holiday (DR-09.6, D-DR-083).
  return `${name} must answer within ${monthWords(periods.months)} of getting your request. It can take up to ${moreMonthWords(periods.extensionMonths)} if the request is complex or it has many requests, but only if it tells you, with the reasons, within the first ${monthWords(periods.months).replace(/^one /, "")}. Downlink moves a due date off a weekend, not a public holiday: if the date is a holiday where the company is, it has one more working day. If the date passes, you can send a reminder or complain.`;
}

/** The help on an extended request. */
export function extensionHelp(periods: Periods | null | undefined): string {
  const rule = periods ? periods.extensionWords : "A company can ask for more time for a complex request.";
  return `${rule} The due date moves only as far as the law allows.`;
}

/** Why the due date stops short of the company's own, when it claimed more than the law allows. */
export function capLine(view: RequestView): string | undefined {
  const line = view.deadline;
  if (!line?.claimed || !line.due || line.claimed <= line.due || !view.periods) return undefined;
  return `They said ${shortDate(line.claimed)}. The law allows ${moreMonthWords(view.periods.extensionMonths)} at most, so the due date is ${shortDate(line.due)}. Their date is kept in the progress.`;
}

/** Under "Claimed more time": the latest the law allows. */
export function extensionLimitLine(view: RequestView): string | undefined {
  if (!view.deadline || !view.periods) return undefined;
  return `The law allows ${moreMonthWords(view.periods.extensionMonths)} at most: until ${shortDate(view.deadline.cap)}. Their date is kept, and the due date stops there.`;
}

/**
 * The two lines of the ID box: the pause, and what proof does, by the law's
 * rule. The GDPR resumes the days left; the UK GDPR starts a new period.
 * Both count from the day the proof reaches them (DR-11.3, D-DR-074).
 */
export function proofLines(periods: Periods | null | undefined): { paused: string; then: string } {
  const months = monthWords(periods?.months ?? 1);
  if (periods?.idRule === "pause") {
    return {
      paused: "The deadline is paused. When they get your proof, the days left start again.",
      then: "Then the days left run again from the day they get it.",
    };
  }
  const period = months === "one month" ? "a new month" : `a new ${months}`;
  return {
    paused: `The deadline is paused. When they get your proof, ${period} starts.`,
    then: `Then it is due ${months} from the day they get it.`,
  };
}

/** The help on a request waiting on proof, by the law's rule (DR-11.6). */
export function idHelp(view: RequestView): string {
  const rule =
    view.periods?.idRule === "pause"
      ? "The deadline pauses until they get it, then the days left start again."
      : `The deadline pauses until they get it, and under the ${view.law ?? "law"} a new ${monthWords(view.periods?.months ?? 1).replace(/^one /, "")} then starts.`;
  return `A company may ask for proof when it is not sure the request is yours. ${rule} If they asked for proof late, the clock may not have stopped at all. It should ask only for what it needs: for an online account, a reply from your account's address or a login is usually enough.`;
}

/** An answer can be complained about once the deadline has passed: it came late, or it is late now. */
export function canComplain(view: RequestView): boolean {
  return Boolean(view.lateDays) || Boolean(view.lastAnswer?.late);
}
