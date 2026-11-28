// The states a still page can draw (D-DS-109, gap 12). The app's gallery and
// tools/design/kit-css.mjs both use it, so the static page and the app draw a
// hover the same way. Node reads this file as it is, so it imports nothing.

/**
 * A still page, as a frame is: frames/shared/frame.css, "No motion". A test
 * in tools/design/kit-css.test.mjs holds the two to the same rules.
 */
export const STILL = `:root, :root[data-look] { --motion-fast: 0ms !important; --motion-quick: 0ms !important; --motion-base: 0ms !important; --motion-gentle: 0ms !important; --motion-slow: 0ms !important; --motion-rise: 0px !important; --motion-wait: 0ms !important; }
*, *::before, *::after { animation-play-state: paused !important; }`;

/** Each pseudo-class, and the word `data-show` holds for it. */
const SHOWN: Record<string, string> = {
  hover: "hover",
  active: "pressed",
  "focus-visible": "focus",
  "focus-within": "focus",
};

/**
 * A stylesheet whose state rules also match an attribute, so a still page
 * draws a piece's own hover with `data-show="hover"`. `:is()` weighs as its
 * heaviest part, and an attribute weighs as a pseudo-class does, so no rule
 * wins that did not before.
 */
export function withShown(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\/|:(focus-visible|focus-within|hover|active)(?![\w-])/g, (whole, pseudo: string | undefined) =>
    pseudo ? `:is(:${pseudo}, [data-show~="${SHOWN[pseudo]}"])` : whole,
  );
}
