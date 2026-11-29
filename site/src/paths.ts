// A page's address from its file under src/pages, for the sitemap: index.astro
// is "/", why.astro is "/why/", and docs/uplink.md is "/docs/uplink/".
export function pagePath(file: string): string {
  const path = file.replace(/^\.\//, "").replace(/\.(astro|md)$/, "").replace(/(^|\/)index$/, "");
  return path ? `/${path}/` : "/";
}
