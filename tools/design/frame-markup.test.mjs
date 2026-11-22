import assert from "node:assert/strict";
import { test } from "node:test";

import { galleryMarkup, staleMarkup } from "./frame-markup.mjs";

const GALLERY = galleryMarkup(`
  <div class="fo-GuideTabs-tabs"><button class="fo-GuideTabs-tab">Desktop</button>
    <button class="fo-GuideTabs-add fo-Button-button fo-Button-text">Add a task</button></div>
  <div class="fo-Reply-reply"><div class="fo-Table-wrap"><table class="fo-Table-table"><tr><td>Tuta</td></tr></table></div></div>
  <label class="fo-Choice-choice"><input type="checkbox"><span class="fo-Choice-label">Tick</span></label>
  <div class="fo-Choice-choice"></div>`);

const stale = (html) => staleMarkup(html, GALLERY);

test("a frame that writes the gallery's markup passes", () => {
  assert.deepEqual(stale('<div class="fo-GuideTabs-tabs"><button class="fo-GuideTabs-tab">Phone</button></div>'), []);
  assert.deepEqual(stale('<label class="fo-Choice-choice"><input type="radio"></label>'), []);
  assert.deepEqual(stale('<button class="gm-Move-again">Again</button><script>const x = "<table>";</script>'), []);
});

// The two misses that led to this check, as the frames held them.
test("Add a task without Button's classes fails (4cd59d26)", () => {
  const found = stale('<div class="fo-GuideTabs-tabs"><button type="button" class="fo-GuideTabs-add"><span class="i i-plus"></span>Add a task</button></div>');
  assert.ok(found.includes("fo-GuideTabs-add is written without fo-Button-button, which the piece always writes beside it"));
});

test("Reply's table without Table's classes fails (325bc182)", () => {
  assert.deepEqual(stale('<div class="reply mt-3"><div class="table-wrap"><table class="table"></table></div></div>'), [
    "a bare <table>, and the gallery only draws one with a piece's class",
  ]);
});

test("a class on another element, outside its part, or no longer drawn fails", () => {
  assert.match(stale('<span class="fo-GuideTabs-tab"></span>').join(), /is on a <span>.*sits outside fo-GuideTabs-tabs/);
  assert.deepEqual(stale('<div class="fo-Reply-tableWrap"></div>'), ["fo-Reply-tableWrap is drawn nowhere on the gallery"]);
});

test("a piece the gallery does not hold is left alone", () => {
  assert.deepEqual(stale('<a class="fo-Sidebar-item"></a>'), []);
});
