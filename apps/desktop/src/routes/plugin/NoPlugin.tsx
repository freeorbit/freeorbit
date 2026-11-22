import { Placeholder } from "@freeorbit/ui-kit";

/** An address that names no plugin. Nothing can load, so there is no Try again (D-DS-103). */
export function NoPlugin({ id }: { id: string }) {
  return (
    <Placeholder state="failed" title={`No plugin called ${id}`}>
      Pick a plugin in the sidebar, or open the Catalog.
    </Placeholder>
  );
}
