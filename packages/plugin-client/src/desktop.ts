import { isWebAddress } from "./format";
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


/** Tests set `window.__freeorbitLinkStub` to an array, and links are recorded there instead of opened (the link-stub rule). */
type LinkStubWindow = { __freeorbitLinkStub?: string[] };

/** Open a web address in the browser. Only http and https go to the browser. The capability also allows mailto:, for `openMailDraft`. */
export async function openWebAddress(address: string): Promise<void> {
  if (!isWebAddress(address)) return;
  const stub = (globalThis as LinkStubWindow).__freeorbitLinkStub;
  if (Array.isArray(stub)) {
    stub.push(address);
    return;
  }
  await openUrl(address);
}

/** Open a mail draft in the user's mail app. Only a `mailto:` address is opened, and nothing is sent. */
export async function openMailDraft(address: string): Promise<void> {
  if (!address.toLowerCase().startsWith("mailto:")) return;
  const stub = (globalThis as LinkStubWindow).__freeorbitLinkStub;
  if (Array.isArray(stub)) {
    stub.push(address);
    return;
  }
  await openUrl(address);
}
