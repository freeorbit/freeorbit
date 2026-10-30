import { useEffect, useRef, useState, type KeyboardEvent } from "react";

import { Icon } from "./Icon.tsx";
import styles from "./Select.module.css";

export interface SelectOption {
  value: string;
  label: string;
}

/**
 * Pick one from a short list, drawn with the shared tokens. The browser's own
 * select opens a system list that ignores the theme, so plain select is not used.
 */
export function Select({
  label,
  options,
  value,
  placeholder = "Choose",
  disabled = false,
  onChange,
}: {
  /** Read out for the control. The row beside it can say the same thing. */
  label: string;
  options: SelectOption[];
  value: string;
  placeholder?: string;
  disabled?: boolean;
  onChange: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const current = options.find((option) => option.value === value);

  useEffect(() => {
    if (!open) return;
    list.current?.focus();
    function onOutside(event: MouseEvent) {
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    }
    document.addEventListener("mousedown", onOutside);
    return () => document.removeEventListener("mousedown", onOutside);
  }, [open]);

  function show() {
    setActive(Math.max(0, options.findIndex((option) => option.value === value)));
    setOpen(true);
  }

  function close() {
    setOpen(false);
    trigger.current?.focus();
  }

  function choose(option: SelectOption | undefined) {
    close();
    if (option && option.value !== value) onChange(option.value);
  }

  function onTriggerKey(event: KeyboardEvent) {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      show();
    }
  }

  function onListKey(event: KeyboardEvent) {
    const last = options.length - 1;
    const moves: Record<string, number> = {
      ArrowDown: Math.min(active + 1, last),
      ArrowUp: Math.max(active - 1, 0),
      Home: 0,
      End: last,
    };
    const next = moves[event.key];
    if (next !== undefined) {
      setActive(next);
    } else if (event.key === "Enter" || event.key === " ") {
      choose(options[active]);
    } else if (event.key === "Escape") {
      close();
    } else if (event.key === "Tab") {
      setOpen(false);
      return;
    } else {
      return;
    }
    // Keep the key from reaching a dialog or the page behind the list.
    event.preventDefault();
    event.stopPropagation();
  }

  return (
    <div ref={box} className={styles.box}>
      <button
        ref={trigger}
        type="button"
        className={styles.trigger}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={label}
        disabled={disabled}
        onClick={() => (open ? close() : show())}
        onKeyDown={onTriggerKey}
      >
        <span className={current ? undefined : styles.placeholder}>{current?.label ?? placeholder}</span>
        <Icon name="expanded" />
      </button>
      {open && (
        <ul
          ref={list}
          className={styles.list}
          role="listbox"
          aria-label={label}
          aria-activedescendant={`${label}-${active}`}
          tabIndex={-1}
          onKeyDown={onListKey}
        >
          {options.map((option, index) => (
            <li
              key={option.value}
              id={`${label}-${index}`}
              role="option"
              aria-selected={option.value === value}
              className={[
                styles.option,
                option.value === value ? styles.selected : "",
                index === active ? styles.active : "",
              ]
                .filter(Boolean)
                .join(" ")}
              onMouseEnter={() => setActive(index)}
              onClick={() => choose(option)}
            >
              {option.label}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
