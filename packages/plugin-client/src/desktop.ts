import { documentDir, homeDir } from "@tauri-apps/api/path";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { commands } from "./bindings";
import { isWebAddress, saveStartPath } from "./format";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";

// What the desktop gives a plugin UI beyond commands: the system file pickers
// and the browser. A plugin UI uses these instead of the Tauri packages, so
// the dialog options and the web-address rule live in one place.

export interface FileFilter {
  name: string;
  extensions: string[];
}

/**
 * The end-to-end tester sets `window.__freeorbitPickStub` to the answers a
 * person would give the system pickers, as the link stub does for links
 * (e2e-test skill). An answer not set opens the real picker.
 */
type PickStubWindow = { __freeorbitPickStub?: { file?: string; files?: string[]; folder?: string; save?: string } };

function stubbed(kind: "file" | "folder" | "save"): string | undefined {
  return (globalThis as PickStubWindow).__freeorbitPickStub?.[kind];
}

/** Ask for one existing file. Null when the user cancels. */
export async function pickFile(options: { title: string; filters?: FileFilter[] }): Promise<string | null> {
  const stub = stubbed("file");
  if (stub !== undefined) return stub;
  const picked = await open({ multiple: false, directory: false, ...options });
  return typeof picked === "string" ? picked : null;
}

/** Ask for one or more existing files, chosen together. Empty when the user cancels. */
export async function pickFiles(options: { title: string; filters?: FileFilter[] }): Promise<string[]> {
  const stub = (globalThis as PickStubWindow).__freeorbitPickStub;
  if (stub?.files !== undefined) return stub.files;
  if (stub?.file !== undefined) return [stub.file];
  const picked = await open({ multiple: true, directory: false, ...options });
  if (Array.isArray(picked)) return picked;
  return typeof picked === "string" ? [picked] : [];
}

/** Ask for one folder. Null when the user cancels. */
export async function pickFolder(options: { title: string }): Promise<string | null> {
  const stub = stubbed("folder");
  if (stub !== undefined) return stub;
  const picked = await open({ multiple: false, directory: true, ...options });
  return typeof picked === "string" ? picked : null;
}

/** Ask where to save a new file. Null when the user cancels. */
export async function pickSaveTarget(options: {
  title: string;
  defaultPath?: string;
  filters?: FileFilter[];
}): Promise<string | null> {
  const stub = stubbed("save");
  if (stub !== undefined) return stub;
  // A bare file name opens where the app runs, which from the AppImage is its
  // read-only mount, so it starts in Documents, or home (D-APP-158).
  const folder = await documentDir().catch(() => homeDir().catch(() => null));
  const picked = await save({ ...options, defaultPath: saveStartPath(options.defaultPath, folder) });
  return typeof picked === "string" ? picked : null;
}

/** The file name at the end of a picked path, on any platform. */
export function pickedName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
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

/**
 * Copy text, and say whether it worked. The clipboard can refuse, so a page
 * says so plainly and goes on, rather than showing the browser's error (E2E-020, MOD-109).
 */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

/**
 * The app's own window buttons (D-DS-173): what the system's frame would do.
 * `watch` tells the caller whether the window is maximized and focused now and
 * after each change, and returns its own stop.
 */
export const appWindow = {
  minimize: () => getCurrentWindow().minimize(),
  toggleMaximize: () => getCurrentWindow().toggleMaximize(),
  close: () => getCurrentWindow().close(),
  /** Whether the system draws the window's frame; false when the app draws its own title bar. */
  framed: () => getCurrentWindow().isDecorated(),
  /** Whether the system always draws the frame here, so the Title bar choice is hidden (D-DS-220). */
  titleBarFixed: () => commands.titleBarFixed(),
  /** The system's window menu, where the drag area was right-clicked. */
  menu: () => commands.windowMenu(),
  watch(onChange: (state: { maximized: boolean; focused: boolean }) => void): () => void {
    const window = getCurrentWindow();
    let state = { maximized: false, focused: true };
    // Told only when something changed (PERF-095).
    const set = (next: typeof state) => {
      if (next.maximized === state.maximized && next.focused === state.focused) return;
      state = next;
      onChange(next);
    };
    void Promise.all([window.isMaximized(), window.isFocused()]).then(([maximized, focused]) => set({ maximized, focused }));
    // A drag-resize sends many events: maximized is read at most once a frame.
    let frame = 0;
    const resized = () => {
      if (frame) return;
      frame = requestAnimationFrame(() => {
        frame = 0;
        void window.isMaximized().then((maximized) => set({ ...state, maximized }));
      });
    };
    const stops = [window.onResized(resized), window.onFocusChanged(({ payload }) => set({ ...state, focused: payload }))];
    return () => {
      cancelAnimationFrame(frame);
      stops.forEach((stop) => void stop.then((unlisten) => unlisten()));
    };
  },
};
