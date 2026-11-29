import assert from "node:assert/strict";
import { test } from "node:test";

import { isTextField, isToggleKey, keepCollapsed, readCollapsed } from "./useSidebar.ts";

const key = (k: string, mods: Partial<Record<"ctrlKey" | "metaKey" | "altKey" | "shiftKey", boolean>> = {}) => ({
  key: k,
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});

test("F9, Ctrl+B, or Cmd+B, alone, collapses or expands the sidebar (APP-25.10)", () => {
  assert.equal(isToggleKey(key("F9")), true);
  assert.equal(isToggleKey(key("b", { ctrlKey: true })), true);
  assert.equal(isToggleKey(key("B", { metaKey: true })), true);
  assert.equal(isToggleKey(key("b")), false);
  assert.equal(isToggleKey(key("F9", { ctrlKey: true })), false);
  assert.equal(isToggleKey(key("F9", { shiftKey: true })), false);
  assert.equal(isToggleKey(key("b", { ctrlKey: true, shiftKey: true })), false);
  assert.equal(isToggleKey(key("n", { ctrlKey: true })), false);
});


test("keys typed in a text field are left to it, and others toggle the sidebar (APP-25.10)", () => {
  const rows: [string, { tagName: string; type?: string; isContentEditable?: boolean } | null, boolean][] = [
    ["a text input", { tagName: "INPUT", type: "text" }, true],
    ["an input with no type", { tagName: "INPUT" }, true],
    ["a search input", { tagName: "INPUT", type: "search" }, true],
    ["a password input", { tagName: "INPUT", type: "password" }, true],
    ["a tick box", { tagName: "INPUT", type: "checkbox" }, false],
    ["a radio", { tagName: "INPUT", type: "radio" }, false],
    ["a text area", { tagName: "TEXTAREA" }, true],
    ["a select", { tagName: "SELECT" }, true],
    ["an editable box", { tagName: "DIV", isContentEditable: true }, true],
    ["a button", { tagName: "BUTTON" }, false],
    ["a link", { tagName: "A" }, false],
    ["nothing", null, false],
  ];
  for (const [name, target, typing] of rows) assert.equal(isTextField(target), typing, name);
});

test("the collapsed sidebar is kept for the next start, and expanding keeps nothing (APP-25.10)", () => {
  const store = new Map<string, string>();
  const was = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: {
      getItem: (key: string) => store.get(key) ?? null,
      setItem: (key: string, value: string) => store.set(key, value),
      removeItem: (key: string) => store.delete(key),
    },
  });
  try {
    assert.equal(readCollapsed(), false);
    keepCollapsed(true);
    assert.equal(readCollapsed(), true);
    keepCollapsed(false);
    assert.equal(readCollapsed(), false);
    assert.equal(store.size, 0);
  } finally {
    if (was) Object.defineProperty(globalThis, "localStorage", was);
    else delete (globalThis as { localStorage?: unknown }).localStorage;
  }
});
