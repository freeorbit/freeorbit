import { Icon } from "../../content/Icon/Icon.tsx";
import { Menu } from "../Menu/Menu.tsx";
import styles from "./Select.module.css";
import { startsGroup } from "./selectOptions.ts";
import { useSelectList } from "./useSelectList.ts";

export interface SelectOption {
  value: string;
  label: string;
  /** A heading the option sits under. Options of one group come together. */
  group?: string;
}

interface SelectProps {
  /** Read out for the control. The row beside it can say the same thing. */
  label: string;
  options: SelectOption[];
  value: string;
  placeholder?: string;
  /** The search field's placeholder, such as "Search countries". Leave out for a short list. */
  search?: string;
  disabled?: boolean;
  /** The value was refused: a stronger border, and the page's line under it says why (D-DS-084). */
  invalid?: boolean;
  /** Field is a form's pick; small is a toolbar filter, as a small Button; text is accent words, such as Change category. */
  look?: "field" | "small" | "text";
  /** Words the button shows in place of the pick, such as "Change category". */
  shows?: string;
  /** Fills its row, the pick at the start and the chevron at the end, as a model list beside its place (UI-051). */
  wide?: boolean;
  onChange: (value: string) => void;
}

/**
 * Pick one from a list, drawn with the shared tokens. The browser's own
 * select opens a system list that ignores the theme, so plain select is not used.
 * A long list passes `search`, which puts a search field at the top of the open list.
 */
export function Select({ label, options, value, placeholder = "Choose", search, disabled = false, invalid = false, look = "field", shows, wide = false, onChange }: SelectProps) {
  const idBase = label.replace(/\W+/g, "-");
  const { open, query, setQuery, active, setActive, box, trigger, list, field, shown, show, close, choose, onTriggerKey, onListKey } =
    useSelectList({ options, value, search, idBase, onChange });
  const current = options.find((option) => option.value === value);

  return (
    <div ref={box} className={wide ? `${styles.box} ${styles.wide}` : styles.box}>
      <button
        ref={trigger}
        type="button"
        className={look === "field" ? styles.trigger : `${styles.trigger} ${styles[look]}`}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={label}
        aria-invalid={invalid || undefined}
        disabled={disabled}
        onClick={() => (open ? close() : show())}
        onKeyDown={onTriggerKey}
      >
        <span className={current || shows ? undefined : styles.placeholder}>{shows ?? current?.label ?? placeholder}</span>
        <Icon name="expanded" />
      </button>
      {open && (
        <Menu className={search ? `${styles.menu} ${styles.searchable}` : styles.menu}>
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
        </Menu>
      )}
    </div>
  );
}
