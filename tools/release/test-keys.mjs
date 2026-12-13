// Throwaway minisign keys and signatures for the release tests, made in memory
// so no real key is ever used.

import { createHash, generateKeyPairSync, sign } from "node:crypto";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const KEY_ID = Buffer.from("0badc0ffee123456", "hex");

/** A minisign key pair in the base64 text form Tauri writes, made here so no real key is used. */
export function testKey(keyId = KEY_ID) {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  const raw = publicKey.export({ format: "der", type: "spki" }).subarray(-32);
  const pub = `untrusted comment: minisign public key\n${Buffer.concat([Buffer.from("Ed"), keyId, raw]).toString("base64")}\n`;
  return { privateKey, keyId, pub: Buffer.from(pub).toString("base64") };
}

/** A prehashed minisign signature of some bytes, as Tauri's `.sig` text. */
export function testSignature({ privateKey, keyId }, bytes, comment = "timestamp:1\tfile:x") {
  const signature = sign(null, createHash("blake2b512").update(bytes).digest(), privateKey);
  const global = sign(null, Buffer.concat([signature, Buffer.from(comment)]), privateKey);
  const text = `untrusted comment: signature\n${Buffer.concat([Buffer.from("ED"), keyId, signature]).toString("base64")}\ntrusted comment: ${comment}\n${global.toString("base64")}\n`;
  return Buffer.from(text).toString("base64");
}

/** A folder with an AppImage and a setup, each signed by the key. */
export function signedFolder(key, version = "0.2.0") {
  const dir = mkdtempSync(join(tmpdir(), "feed-"));
  for (const name of [`App_${version}_amd64.AppImage`, `App_${version}_x64-setup.exe`, `App_${version}_aarch64.app.tar.gz`]) {
    const bytes = Buffer.from(`installer ${name}`);
    writeFileSync(join(dir, name), bytes);
    writeFileSync(join(dir, `${name}.sig`), testSignature(key, bytes));
  }
  // The Mac disk image is signed too, but the feed never names it.
  const image = Buffer.from("disk image");
  writeFileSync(join(dir, `App_${version}_aarch64.dmg`), image);
  writeFileSync(join(dir, `App_${version}_aarch64.dmg.sig`), testSignature(key, image));
  return dir;
}
