import { useEffect, type RefObject } from "react";

/** Close an open menu when a click lands outside its box. */
export function useCloseOnOutside(open: boolean, setOpen: (open: boolean) => void, box: RefObject<HTMLElement | null>) {
  useEffect(() => {
    if (!open) return;
    function away(event: MouseEvent) {
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    }
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open, setOpen, box]);
}
