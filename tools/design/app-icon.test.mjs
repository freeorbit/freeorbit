import assert from "node:assert/strict";
import { test } from "node:test";

import { readIco, writeIco } from "./app-icon.mjs";

const png = (tag) => Buffer.from(`\x89PNG-${tag}`);

test("an .ico written from images reads back the same images", () => {
  const images = new Map([
    [32, png("32")],
    [16, png("16")],
    [256, png("256")],
  ]);
  const back = readIco(writeIco(images));
  assert.deepEqual([...back.keys()], [16, 32, 256]);
  for (const [size, data] of images) assert.deepEqual(back.get(size), data);
});

test("a 256 px image is written with size 0, as the format requires", () => {
  const ico = writeIco(new Map([[256, png("256")]]));
  assert.equal(ico[6], 0);
  assert.equal(ico[7], 0);
});

test("replacing one size keeps the others", () => {
  const images = readIco(writeIco(new Map([[16, png("old")], [48, png("48")]])));
  images.set(16, png("new"));
  const back = readIco(writeIco(images));
  assert.deepEqual(back.get(16), png("new"));
  assert.deepEqual(back.get(48), png("48"));
});

test("a file that is not an .ico is refused", () => {
  assert.throws(() => readIco(Buffer.from("not an icon file")), /not an .ico/);
});
