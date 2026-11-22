// Reads the pixels of a PNG as Chromium writes one: 8 bits a channel, RGB or
// RGBA, not interlaced. So the snapshot check needs no image library.

import { inflateSync } from "node:zlib";

/** The picture's size, its bytes a pixel, and its bytes, row after row. */
export function pixels(png) {
  let at = 8;
  let width = 0;
  let height = 0;
  let size = 4;
  const data = [];
  while (at < png.length) {
    const length = png.readUInt32BE(at);
    const type = png.toString("ascii", at + 4, at + 8);
    const body = png.subarray(at + 8, at + 8 + length);
    if (type === "IHDR") {
      width = body.readUInt32BE(0);
      height = body.readUInt32BE(4);
      if (body[8] !== 8 || (body[9] !== 2 && body[9] !== 6) || body[12] !== 0) throw new Error("A PNG this reader does not know: it reads 8-bit RGB or RGBA, not interlaced.");
      size = body[9] === 6 ? 4 : 3;
    }
    if (type === "IDAT") data.push(body);
    at += 12 + length;
  }
  const raw = inflateSync(Buffer.concat(data));
  const stride = width * size;
  const bytes = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    const from = y * (stride + 1) + 1;
    const to = y * stride;
    if (filter === 0) {
      raw.copy(bytes, to, from, from + stride);
      continue;
    }
    for (let x = 0; x < stride; x++) {
      const left = x >= size ? bytes[to + x - size] : 0;
      const up = y ? bytes[to + x - stride] : 0;
      const corner = y && x >= size ? bytes[to + x - stride - size] : 0;
      let add = filter === 1 ? left : filter === 2 ? up : filter === 3 ? (left + up) >> 1 : 0;
      if (filter === 4) {
        const guess = left + up - corner;
        const toLeft = Math.abs(guess - left);
        const toUp = Math.abs(guess - up);
        const toCorner = Math.abs(guess - corner);
        add = toLeft <= toUp && toLeft <= toCorner ? left : toUp <= toCorner ? up : corner;
      }
      bytes[to + x] = (raw[from + x] + add) & 255;
    }
  }
  return { width, height, size, bytes };
}

/** The bytes of one box of a picture, cut to what the picture holds. */
export function cut(picture, [x, y, width, height]) {
  const { size, bytes } = picture;
  const wide = Math.min(width, picture.width - x);
  const high = Math.min(height, picture.height - y);
  const out = Buffer.alloc(wide * high * size);
  for (let row = 0; row < high; row++) {
    const from = ((y + row) * picture.width + x) * size;
    bytes.copy(out, row * wide * size, from, from + wide * size);
  }
  return out;
}
