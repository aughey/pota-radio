import { cp, readFile, rename, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
const manifest = JSON.parse(
  await readFile("vendor/cw-engine/models/deepcw-manifest.json", "utf8"),
);
for (const file of manifest.files) {
  const bytes = await readFile("vendor/cw-engine/" + file.file);
  if (
    bytes.length !== file.bytes ||
    createHash("sha256").update(bytes).digest("hex") !== file.sha256
  )
    throw new Error("DeepCW integrity check failed: " + file.file);
}
await cp("vendor/cw-engine", "web-dist/cw", { recursive: true });
await cp("web/cw-worker.js", "web-dist/cw/cw-worker.js");
await cp("web/mic-worklet.js", "web-dist/cw/mic-worklet.js");
await cp("web/audio-core.js", "web-dist/cw/audio-core.js");
console.log("Verified DeepCW model, metadata and runtime hashes.");
// The WASM loader imports this bridge indirectly. Give it a content-derived URL
// so a reload cannot reuse an older audio runtime from the browser cache.
const bridge = await readFile("web-dist/bridge.js");
const bridgeName = `bridge-${createHash("sha256").update(bridge).digest("hex").slice(0, 16)}.js`;
await rename("web-dist/bridge.js", `web-dist/${bridgeName}`);
// wasm-bindgen places this module at snippets/<crate-hash>/src/bridge.js.
// Resolve from that module so both / and /<repository>/ hosting work.
const wrapper = `export * from '../../../web/${bridgeName}';\n`;
if (await readFile("src/bridge.js", "utf8") !== wrapper)
  await writeFile("src/bridge.js", wrapper);
