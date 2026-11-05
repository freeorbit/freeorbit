/**
 * Copy text, and say whether it worked. The clipboard can refuse, so a page
 * says so plainly and goes on, rather than showing the browser's error (E2E-020).
 */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}
