import { useState, type ReactNode } from "react";

import { commands, type EventKind, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine } from "@freeorbit/ui-kit";

import { today } from "../../today.ts";
import { extensionLimitLine } from "./dueLines.ts";
import styles from "../Requests.module.css";

const MARKS: { kind: EventKind; label: string; title: (name: string) => string }[] = [
  { kind: "acknowledged", label: "Acknowledged", title: (name) => `${name} acknowledged your request` },
  { kind: "id-asked", label: "Asked for my ID", title: (name) => `${name} asked for proof of who you are` },
  { kind: "extended", label: "Claimed more time", title: (name) => `${name} claimed more time` },
  { kind: "answered", label: "Answered", title: (name) => `${name} answered` },
  { kind: "refused", label: "Refused", title: (name) => `${name} refused` },
];

const AGAIN = { kind: "id-asked" as const, label: "They asked again", title: (name: string) => `${name} asked for proof again` };

/** "Mark what the company did": one button per kind, and the form it opens (DR-10, DR-11). */
export function MarkForm({
  view,
  onView,
  kinds,
}: {
  view: RequestView;
  onView: (next: RequestView) => void;
  /** The marks this status offers, in the order the frames show them. */
  kinds: EventKind[];
}) {
  const [kind, setKind] = useState<EventKind | null>(null);
  const [on, setOn] = useState(today());
  const [note, setNote] = useState("");
  const [value, setValue] = useState("");
  const [ticks, setTicks] = useState<number[]>([]);
  const { busy, error, run } = useAction();
  const name = view.company.name;
  // While paused for proof, a new request for it is "They asked again" (E2E-011).
  const marks = view.status === "waiting-on-id" ? MARKS.map((mark) => (mark.kind === "id-asked" ? AGAIN : mark)) : MARKS;
  const shown = kinds.flatMap((kind) => marks.filter((mark) => mark.kind === kind));
  const open = marks.find((mark) => mark.kind === kind);

  function choose(next: EventKind) {
    setKind(kind === next ? null : next);
    setOn(today());
    setNote("");
    setValue("");
    setTicks([]);
  }

  async function save() {
    if (!kind) return;
    await run(async () => {
      onView(await unwrap(commands.downlinkMark(view.id, { kind, on, note, value: value || null, ticks }, today())));
      setKind(null);
    });
  }

  const field = (id: string, label: string, control: ReactNode, hint?: string) => (
    <div className={styles.formRow}>
      <label htmlFor={id} className={styles.formLabel}>
        {label}:
      </label>
      <div className={styles.formField}>
        {control}
        {hint && <p className={styles.muted}>{hint}</p>}
      </div>
    </div>
  );

  return (
    <div>
      <div className={styles.label}>Mark what {name} did</div>
      <div className={styles.buttons}>
        {shown.map((mark) => (
          <Button key={mark.kind} className={styles.compact} variant={kind === mark.kind ? "primary" : "quiet"} disabled={busy} onClick={() => choose(mark.kind)}>
            {mark.label}
          </Button>
        ))}
      </div>
      {open && kind && (
        <div className={styles.box}>
          <div className={styles.boxTitle}>{open.title(name)}</div>
          {field("mark-on", "On", <input id="mark-on" type="date" className={styles.input} value={on} min={view.sentOn ?? undefined} max={today()} onChange={(event) => event.target.value && setOn(event.target.value)} />)}
          {kind === "acknowledged" &&
            field("mark-value", "Their reference", <input id="mark-value" className={styles.input} value={value} placeholder="Optional, such as a case number" onChange={(event) => setValue(event.target.value)} />, "Later letters to them include it.")}
          {kind === "extended" &&
            field(
              "mark-value",
              "New due date they gave",
              <input id="mark-value" type="date" className={styles.input} value={value} min={on} onChange={(event) => setValue(event.target.value)} />,
              extensionLimitLine(view),
            )}
          {kind === "refused" &&
            field("mark-value", "The reason they gave", <input id="mark-value" className={styles.input} value={value} onChange={(event) => setValue(event.target.value)} />)}
          {kind === "answered" && (
            <fieldset className={styles.ticks}>
              <legend className={styles.muted}>What came. A full answer has all of these.</legend>
              {view.answerItems.map((item, index) => (
                <label key={item}>
                  <input
                    type="checkbox"
                    checked={ticks.includes(index)}
                    onChange={() => setTicks(ticks.includes(index) ? ticks.filter((tick) => tick !== index) : [...ticks, index])}
                  />
                  {item}
                </label>
              ))}
            </fieldset>
          )}
          {field("mark-note", kind === "id-asked" ? "What they asked for" : "A note", <input id="mark-note" className={styles.input} value={note} placeholder="Optional" onChange={(event) => setNote(event.target.value)} />)}
          <div className={styles.buttons}>
            <Button variant="primary" disabled={busy || (kind === "extended" && !value)} onClick={() => void save()}>
              Save
            </Button>
            <Button disabled={busy} onClick={() => setKind(null)}>
              Cancel
            </Button>
          </div>
          <ErrorLine text={error} />
        </div>
      )}
    </div>
  );
}
