import { openPart, partHref } from "./parts";

/** A link to one part of a plugin, such as "Go to Prepare", that opens it in
 *  place. `className` draws it, from the ui-kit's `linkClass`, since this
 *  package does not depend on the ui-kit; with none it is the webview's own. */
export function PartLink({ plugin, part, className, children }: { plugin: string; part: string; className: string; children: string }) {
  return (
    <a
      className={className}
      href={partHref(plugin, part)}
      onClick={(event) => {
        event.preventDefault();
        openPart(plugin, part);
      }}
    >
      {children}
    </a>
  );
}
