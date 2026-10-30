import { open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";

// What the desktop gives a plugin UI beyond commands: the system file pickers
// and the browser. A plugin UI uses these instead of the Tauri packages, so
// the dialog options and the web-address rule live in one place.

export interface FileFilter {
  name: string;
  extensions: string[];
}

/** Ask for one existing file. Null when the user cancels. */
export async function pickFile(options: { title: string; filters?: FileFilter[] }): Promise<string | null> {
  const picked = await open({ multiple: false, directory: false, ...options });
  return typeof picked === "string" ? picked : null;
}

/** Ask for one folder. Null when the user cancels. */
export async function pickFolder(options: { title: string }): Promise<string | null> {
  const picked = await open({ multiple: false, directory: true, ...options });
  return typeof picked === "string" ? picked : null;
}

/** Ask where to save a new file. Null when the user cancels. */
export async function pickSaveTarget(options: {
  title: string;
  defaultPath?: string;
  filters?: FileFilter[];
}): Promise<string | null> {
  const picked = await save(options);
  return typeof picked === "string" ? picked : null;
}

/** The backend's rule: http or https, a host, and no whitespace anywhere. */
export function isWebAddress(address: string): boolean {
  const match = /^https?:\/\/([^/?#]*)/i.exec(address);
  return !!match && match[1] !== "" && !/\s/.test(address);
}

/** Tests set `window.__dealphabetLinkStub` to an array, and links are recorded there instead of opened (the link-stub rule). */
type LinkStubWindow = { __dealphabetLinkStub?: string[] };

/** Open a web address in the browser. Only http and https leave the app, and the capability allows nothing else. */
export async function openWebAddress(address: string): Promise<void> {
  if (!isWebAddress(address)) return;
  const stub = (globalThis as LinkStubWindow).__dealphabetLinkStub;
  if (Array.isArray(stub)) {
    stub.push(address);
    return;
  }
  await openUrl(address);
}
