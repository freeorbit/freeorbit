import { useEffect, useRef, useState, type KeyboardEvent } from "react";

import { Icon } from "../../content/Icon/Icon.tsx";
import styles from "./Select.module.css";
import { filterOptions, startsGroup } from "./selectOptions.ts";
import { useCloseOnOutside } from "../../hooks/useCloseOnOutside.ts";

export interface SelectOption {
  value: string;
  label: string;
  /** A heading the option sits under. Options of one group come together. */
  group?: string;
}

/**
 * Pick one from a list, drawn with the shared tokens. The browser's own
 * select opens a system list that ignores the theme, so plain select is not used.
 * A long list passes `search`, which puts a search field at the top of the open list.
 */
export function Select({
  label,
  options,
  value,
  placeholder = "Choose",
  search,
  disabled = false,
  look = "field",
  shows,
  onChange,
}: {
  /** Read out for the control. The row beside it can say the same thing. */
  label: string;
  options: SelectOption[];
  value: string;
  placeholder?: string;
  /** The search field's placeholder, such as "Search countries". Leave out for a short list. */
  search?: string;
  disabled?: boolean;
  /** Field is a form's pick; small is a toolbar filter, as a small Button; text is accent words, such as Change category. */
  look?: "field" | "small" | "text";
  /** Words the button shows in place of the pick, such as "Change category". */
  shows?: string;
  onChange: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const current = options.find((option) => option.value === value);
  const shown = filterOptions(options, query);
  const idBase = label.replace(/\W+/g, "-");

  useCloseOnOutside(open, setOpen, box);

  useEffect(() => {
    if (!open) return;
    if (search) field.current?.focus();
    else list.current?.focus();
  }, [open, search]);

  // Keep the item the keys are on in view, including the pick when the list opens.
  useEffect(() => {
    if (!open) return;
    list.current?.querySelector(`#${idBase}-${active}`)?.scrollIntoView({ block: "nearest" });
  }, [open, active, idBase]);

  function show() {
    setQuery("");
    setActive(Math.max(0, options.findIndex((option) => option.value === value)));
    setOpen(true);
  }

  function close() {
    setOpen(false);
    // Focus goes back with no ring after a mouse pick; the DOM types lack focusVisible.
    trigger.current?.focus({ focusVisible: false } as FocusOptions);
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
    const last = shown.length - 1;
    const moves: Record<string, number> = {
      ArrowDown: Math.min(active + 1, last),
      ArrowUp: Math.max(active - 1, 0),
    };
    if (!search) Object.assign(moves, { Home: 0, End: last });
    const next = moves[event.key];
    if (next !== undefined) {
      setActive(next);
    } else if (event.key === "Enter" || (event.key === " " && !search)) {
      choose(shown[active]);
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
        className={look === "field" ? styles.trigger : `${styles.trigger} ${styles[look]}`}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={label}
        disabled={disabled}
        onClick={() => (open ? close() : show())}
        onKeyDown={onTriggerKey}
      >
        <span className={current || shows ? undefined : styles.placeholder}>{shows ?? current?.label ?? placeholder}</span>
        <Icon name="expanded" />
      </button>
      {open && (
        <div className={search ? `${styles.menu} ${styles.searchable}` : styles.menu}>
          {search && (
            <label className={styles.search}>
              <Icon name="search" />
              <input
                ref={field}
                type="search"
                value={query}
                placeholder={search}
                aria-label={search}
                aria-controls={`${idBase}-list`}
                aria-activedescendant={shown.length ? `${idBase}-${active}` : undefined}
                onChange={(event) => {
                  setQuery(event.target.value);
                  setActive(0);
                }}
                onKeyDown={onListKey}
              />
            </label>
          )}
          <ul
            ref={list}
            id={`${idBase}-list`}
            className={styles.list}
            role="listbox"
            aria-label={label}
            aria-activedescendant={search || !shown.length ? undefined : `${idBase}-${active}`}
            tabIndex={-1}
            onKeyDown={onListKey}
          >
            {shown.map((option, index) => (
              <li key={option.value} role="presentation">
                {startsGroup(shown, index) && <div className={styles.group}>{option.group}</div>}
                <div
                  id={`${idBase}-${index}`}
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
                </div>
              </li>
            ))}
            {shown.length === 0 && <li className={styles.none}>No match</li>}
          </ul>
        </div>
      )}
    </div>
  );
}
