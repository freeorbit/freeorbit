/**
 * A busy button's click does nothing at all: its own handler does not run, and
 * a submit button does not submit its form (MOD-280). It stays in the tab order.
 */
export function busyClick<E extends { preventDefault: () => void }>(busy: boolean | undefined, onClick: ((event: E) => void) | undefined) {
  if (!busy) return onClick;
  return (event: E) => event.preventDefault();
}
