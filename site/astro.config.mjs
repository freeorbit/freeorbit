// freeorbit.org: a static site, built from site/ and published to the site repo
// (D-APP-122). Nothing on it comes from a third party: fonts, pictures, clips,
// and scripts are all served by the site itself.
import { defineConfig } from "astro/config";
import { fileURLToPath } from "node:url";

const repoRoot = fileURLToPath(new URL("..", import.meta.url));

export default defineConfig({
  site: "https://freeorbit.org",
  // Shiki writes inline styles the content security policy refuses.
  markdown: { syntaxHighlight: false },
  trailingSlash: "always",
  build: { format: "directory" },
  // The pictures come from the repo's media/, shot by pnpm media:capture.
  // A caption file is never inlined: the policy loads media only from the site.
  vite: {
    server: { fs: { allow: [repoRoot] } },
    build: { assetsInlineLimit: (file) => (file.endsWith(".vtt") ? false : undefined) },
  },
  security: {
    csp: {
      directives: [
        "default-src 'self'",
        "img-src 'self' data:",
        "media-src 'self'",
        "font-src 'self'",
        "connect-src 'self'",
        "base-uri 'self'",
        "form-action 'none'",
        "object-src 'none'",
      ],
    },
  },
});
