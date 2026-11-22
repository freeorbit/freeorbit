import { Icon } from "../../content/Icon/Icon.tsx";
import { Tooltip } from "../../content/Tooltip/Tooltip.tsx";
import styles from "./SearchField.module.css";

/**
 * A search box: the search icon and a bare input in one border, the frames'
 * `.field` with `.i-search`. Escape clears it (MOD-234). The label is the
 * placeholder too, unless a placeholder is given. While it holds text an X
 * clears it, as the frames draw it (D-DS-054).
 */
export function SearchField({
  value,
  onChange,
  label,
  placeholder = label,
  className,
}: {
  value: string;
  onChange: (value: string) => void;
  label: string;
  placeholder?: string;
  className?: string;
}) {
  return (
    <label className={className ? `${styles.search} ${className}` : styles.search}>
      <Icon name="search" />
      <input
        type="search"
        value={value}
        placeholder={placeholder}
        aria-label={label}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape" && value !== "") {
            event.preventDefault();
            onChange("");
          }
        }}
      />
      {value !== "" && (
        <Tooltip text="Clear the search" place="below">
          <button type="button" className={styles.clear} aria-label="Clear the search" onClick={() => onChange("")}>
            <Icon name="clear" size="small" />
          </button>
        </Tooltip>
      )}
    </label>
  );
}
