import { useEffect, useRef, useState, type KeyboardEvent } from "react";

import type { SelectOption } from "./Select.tsx";
import { filterOptions } from "./selectOptions.ts";
import { useCloseOnOutside } from "../../hooks/useCloseOnOutside.ts";

/**
 * A Select's open list: whether it is open, the search words, the item the keys
 * are on, the refs it focuses, and the keys for the button and the list.
 */
export function useSelectList({
  options,
  value,
  search,
  idBase,
  onChange,
}: {
  options: SelectOption[];
  value: string;
  search?: string;
  /** The start of each option's id, from the Select's label. */
  idBase: string;
  onChange: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const field = useRef<HTMLInputElement>(null);
  const shown = filterOptions(options, query);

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

  return { open, query, setQuery, active, setActive, box, trigger, list, field, shown, show, close, choose, onTriggerKey, onListKey };
}
