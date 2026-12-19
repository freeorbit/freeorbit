// The headless Chromium the design tools open pages with: the kit's, as
// design:render uses it, so a picture here is the picture a frame gets.

import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

import { openChromium } from "freeorbit-workflow/shared/browser/headless.mjs";
import { loadConfig } from "freeorbit-workflow/features/config/lib/config.mjs";
import { browserFor } from "freeorbit-workflow/shared/platform.mjs";

const ROOT = resolve(import.meta.dirname, "../..");

/** The window a frame is drawn for. */
export const WINDOW = [1280, 800];

/**
 * Run `work` with a browser, and close it after. `work` gets the browser and
 * `open`, which loads a file in the frame's window and waits for its fonts.
 */
export async function withBrowser(work) {
  const browser = await openChromium(ROOT, browserFor(loadConfig(ROOT)));
  try {
    const open = async (file) => {
      await browser.open(pathToFileURL(file).href, ...WINDOW);
      await browser.evaluate("document.fonts.ready.then(() => true)");
    };
    return await work({ browser, open });
  } finally {
    await browser.close();
  }
}
