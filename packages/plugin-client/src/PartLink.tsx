import { openPart, partHref } from "./parts";

/** A link to one part of a plugin, such as "Go to Prepare", that opens it in place. */
export function PartLink({ plugin, part, children }: { plugin: string; part: string; children: string }) {
  return (
    <a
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
