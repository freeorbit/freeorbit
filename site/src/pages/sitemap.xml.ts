// The sitemap: every page the build writes, so search engines find them
// without a third-party plugin (D-APP-131). A page under src/pages, Astro or
// Markdown, is listed unless it is the 404 page or this file.
import type { APIRoute } from "astro";
import { pagePath } from "../paths";

const pages = import.meta.glob(["./**/*.astro", "./**/*.md"]);

export const GET: APIRoute = ({ site }) => {
  const urls = Object.keys(pages)
    .filter((file) => !file.endsWith("404.astro"))
    .map(pagePath)
    .sort()
    .map((path) => `  <url><loc>${new URL(path, site)}</loc></url>`);
  const body = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.join("\n")}\n</urlset>\n`;
  return new Response(body, { headers: { "Content-Type": "application/xml" } });
};
