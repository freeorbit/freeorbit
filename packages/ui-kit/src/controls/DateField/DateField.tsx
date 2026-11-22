import { useEffect, useRef, useState, type KeyboardEvent } from "react";

import { monthWeeks, readDay, showDay } from "../../text/dayText.ts";
import { TextField } from "../Field/Field.tsx";
import { Menu } from "../Menu/Menu.tsx";
import { Icon } from "../../content/Icon/Icon.tsx";
import { Tooltip } from "../../content/Tooltip/Tooltip.tsx";
import { useCloseOnOutside } from "../../hooks/useCloseOnOutside.ts";
import styles from "./DateField.module.css";

const MONTH_NAMES = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const WEEKDAYS = ["M", "T", "W", "T", "F", "S", "S"];

export interface DateFieldProps {
  /** `YYYY-MM-DD`, or "" for none. */
  value: string;
  /** A day was typed or picked, as `YYYY-MM-DD`; "" when an optional field was cleared. */
  onChange: (day: string) => void;
  /** Read out for the field when no `<label>` points at its id. */
  label?: string;
  id?: string;
  min?: string;
  max?: string;
  /** The field may be left empty. */
  optional?: boolean;
  disabled?: boolean;
  className?: string;
}

/**
 * A day, shown as `18 Oct 2026` and typed day first, with a month calendar
 * (decided 2026-11-08). The browser's date input follows the system's format,
 * so it is not used.
 */
export function DateField({ value, onChange, label, id, min, max, optional, disabled, className }: DateFieldProps) {
  const [text, setText] = useState(showDay(value));
  const [refused, setRefused] = useState(false);
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useCloseOnOutside(open, setOpen, box);

  useEffect(() => {
    setText(showDay(value));
    setRefused(false);
  }, [value]);

  const inRange = (day: string) => (!min || day >= min) && (!max || day <= max);

  function commit(raw: string) {
    if (!raw.trim() && optional) {
      setRefused(false);
      if (value) onChange("");
      return;
    }
    const day = readDay(raw);
    if (!day || !inRange(day)) {
      setRefused(true);
      return;
    }
    setRefused(false);
    setText(showDay(day));
    if (day !== value) onChange(day);
  }

  function pick(day: string) {
    setOpen(false);
    commit(day);
  }

  return (
    <div ref={box} className={[styles.box, className].filter(Boolean).join(" ")}>
      <Tooltip text={refused ? "Type a day such as 18 Oct 2026" : null}>
        <TextField
          id={id}
          aria-label={label}
          className={styles.input}
          value={text}
          placeholder="18 Oct 2026"
          invalid={refused}
          disabled={disabled}
          onChange={(event) => setText(event.target.value)}
          onBlur={() => commit(text)}
          onKeyDown={(event) => {
            if (event.key === "Enter") commit(text);
          }}
        />
      </Tooltip>
      <button
        type="button"
        className={styles.open}
        aria-label={`Pick ${label ? label.toLowerCase() : "a day"} from a calendar`}
        aria-expanded={open}
        disabled={disabled}
        onClick={() => setOpen((shown) => !shown)}
      >
        <Icon name="calendar" size="small" />
      </button>
      {open && <Calendar value={readDay(text) ?? value} inRange={inRange} onPick={pick} onClose={() => setOpen(false)} />}
    </div>
  );
}

/** One month at a time, Monday first. Arrow keys move the day; Enter picks it. */
function Calendar({
  value,
  inRange,
  onPick,
  onClose,
}: {
  value: string;
  inRange: (day: string) => boolean;
  onPick: (day: string) => void;
  onClose: () => void;
}) {
  const start = value || new Date().toISOString().slice(0, 10);
  const [shown, setShown] = useState(() => ({ year: Number(start.slice(0, 4)), month: Number(start.slice(5, 7)) }));
  const [active, setActive] = useState(start);
  const grid = useRef<HTMLDivElement>(null);
  useEffect(() => grid.current?.focus(), []);

  function move(months: number) {
    const at = new Date(Date.UTC(shown.year, shown.month - 1 + months, 1));
    setShown({ year: at.getUTCFullYear(), month: at.getUTCMonth() + 1 });
  }

  function onKey(event: KeyboardEvent) {
    const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };
    if (event.key in steps) {
      const at = new Date(`${active}T00:00:00Z`);
      at.setUTCDate(at.getUTCDate() + (steps[event.key] ?? 0));
      const day = at.toISOString().slice(0, 10);
      setActive(day);
      setShown({ year: at.getUTCFullYear(), month: at.getUTCMonth() + 1 });
    } else if (event.key === "Enter" && inRange(active)) {
      onPick(active);
    } else if (event.key === "Escape") {
      onClose();
    } else {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
  }

  return (
    <Menu className={styles.calendar} role="dialog" aria-label="Pick a day">
      <div className={styles.head}>
        <button type="button" className={styles.step} aria-label="Previous month" onClick={() => move(-1)}>
          ‹
        </button>
        <span className={styles.month}>
          {MONTH_NAMES[shown.month - 1]} {shown.year}
        </span>
        <button type="button" className={styles.step} aria-label="Next month" onClick={() => move(1)}>
          ›
        </button>
      </div>
      <div ref={grid} className={styles.grid} role="grid" tabIndex={0} aria-activedescendant={`day-${active}`} onKeyDown={onKey}>
        {WEEKDAYS.map((day, n) => (
          <span key={n} className={styles.weekday} aria-hidden="true">
            {day}
          </span>
        ))}
        {monthWeeks(shown.year, shown.month)
          .flat()
          .map((day, n) =>
            day ? (
              <button
                key={day}
                id={`day-${day}`}
                type="button"
                tabIndex={-1}
                disabled={!inRange(day)}
                aria-pressed={day === value}
                className={[styles.day, day === active && styles.active].filter(Boolean).join(" ")}
                onClick={() => onPick(day)}
              >
                {Number(day.slice(8))}
              </button>
            ) : (
              <span key={`gap-${n}`} />
            ),
          )}
      </div>
    </Menu>
  );
}
