// Checks a Tauri updater signature against the public key, so the sign run
// fails on a wrong key or password before a draft exists. Tauri writes both as
// base64 of minisign text. Node's own crypto does the work, with no dependency.

import { createHash, createPublicKey, verify } from "node:crypto";
import { createReadStream } from "node:fs";

// DER prefix that turns a raw 32-byte Ed25519 key into an SPKI key Node reads.
const ED25519_SPKI = Buffer.from("302a300506032b6570032100", "hex");

const decodeText = (base64) => Buffer.from(base64.trim(), "base64").toString("utf8");

/** The second line of minisign text, decoded, with its algorithm and key id split off. */
function payload(text, size) {
  const bytes = Buffer.from((text.split("\n")[1] ?? "").trim(), "base64");
  if (bytes.length !== size) throw new Error("not a minisign key or signature");
  return { algorithm: bytes.subarray(0, 2).toString("latin1"), keyId: bytes.subarray(2, 10), body: bytes.subarray(10) };
}

/** The public key's id and Node key object, from the base64 `.pub` text Tauri writes. */
export function readPublicKey(base64) {
  const { algorithm, keyId, body } = payload(decodeText(base64), 42);
  if (algorithm !== "Ed") throw new Error("not an Ed25519 minisign public key");
  return { keyId, key: createPublicKey({ key: Buffer.concat([ED25519_SPKI, body]), format: "der", type: "spki" }) };
}

/** The parts of a `.sig` file: algorithm, key id, the signature, and the trusted comment with its signature. */
export function readSignature(base64) {
  const text = decodeText(base64);
  const { algorithm, keyId, body } = payload(text, 74);
  const lines = text.split("\n");
  const comment = lines[2]?.match(/^trusted comment: (.*)$/)?.[1];
  const global = Buffer.from((lines[3] ?? "").trim(), "base64");
  if (comment === undefined || global.length !== 64) throw new Error("the signature has no signed trusted comment");
  return { algorithm, keyId, signature: body, comment, global };
}

/** BLAKE2b-512 of a file, read as a stream so a large installer is not held in memory. */
export async function prehash(path) {
  const hash = createHash("blake2b512");
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest();
}

/** Null when the signature is good for these bytes, or a sentence saying why not. */
export function checkSignature(publicKey, sig, signed) {
  if (!sig.keyId.equals(publicKey.keyId)) return "it was made with another key";
  if (!verify(null, signed, publicKey.key, sig.signature)) return "it does not match the file";
  const comment = Buffer.concat([sig.signature, Buffer.from(sig.comment, "utf8")]);
  if (!verify(null, comment, publicKey.key, sig.global)) return "its trusted comment was changed";
  return null;
}

/** Null when a file's `.sig` text is good for the file, or a sentence saying why not. */
export async function verifyFile(path, sigBase64, publicKeyBase64) {
  const sig = readSignature(sigBase64);
  if (sig.algorithm !== "ED") return "it is not a prehashed signature, which Tauri always writes";
  return checkSignature(readPublicKey(publicKeyBase64), sig, await prehash(path));
}
