/**
 * How the Unsubscribe tab shows the link from the user's own mail (GM-16).
 * Pure, so the rules have tests (TEST-008).
 */

/** The link split so its host can stand out (SEC-052). */
export interface LinkParts {
  /** A web page, opened in the browser; otherwise a mailto draft. */
  web: boolean;
  before: string;
  host: string;
  after: string;
}

export function linkParts(link: string): LinkParts {
  const web = link.toLowerCase().startsWith("https://");
  if (web) {
    const rest = link.slice("https://".length);
    // `\` ends the host as a browser reads it; the backend refuses such a link anyway (SEC-055).
    const end = rest.search(/[/?#\\]/);
    const host = end === -1 ? rest : rest.slice(0, end);
    return { web, before: "https://", host, after: end === -1 ? "" : rest.slice(end) };
  }
  const body = link.slice("mailto:".length);
  const at = body.indexOf("@");
  const end = body.indexOf("?");
  const domainEnd = end === -1 ? body.length : end;
  return {
    web,
    before: `mailto:${body.slice(0, at + 1)}`,
    host: body.slice(at + 1, domainEnd),
    after: body.slice(domainEnd),
  };
}

/** What the tab shows beside the link: Write my own, or the guide under it. */
export function fromMailView(tab: { own?: unknown; ours: string }): { offerWrite: boolean; showGuide: boolean } {
  const guide = Boolean(tab.own) || tab.ours === "covered";
  return { offerWrite: !guide, showGuide: guide };
}
