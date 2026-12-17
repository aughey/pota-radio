import { readFile, rename, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { componentRoots } from "./components.mjs";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const roots = componentRoots();
const { exportWeb } = await import(
  pathToFileURL(resolve(roots["morse-decoder"], "scripts/export-web.mjs"))
);
await exportWeb("web-dist/cw");
console.log("Verified DeepCW assets from the pinned morse-decoder crate.");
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
