// Separate origin keeps QA browsing independent of the operator's real log.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { resolve, extname } from "node:path";
const root = resolve("dist");
const qaFiles = {
  '/__qa/cw': resolve('tests/browser-cw.html'),
  '/__qa/audio': resolve('tests/browser-audio-monitor.html'),
  '/__qa/audio-monitor.js': resolve('web/audio-monitor.js'),
};
const types = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".wasm": "application/wasm",
  ".css": "text/css",
  ".json": "application/json",
};
createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  const file = qaFiles[path] || resolve(root, "." + (path === "/" ? "/index.html" : path));
  if (
    !file.startsWith(root + "\\") &&
    !Object.values(qaFiles).includes(file)
  ) {
    response.writeHead(403).end();
    return;
  }
  try {
    const data = await readFile(file);
    response.writeHead(200, {
      "Content-Type": types[extname(file)] || "application/octet-stream",
    });
    response.end(data);
  } catch {
    response.writeHead(404).end();
  }
}).listen(Number(process.env.QA_PORT || 8082), "127.0.0.1", function () {
  console.log(`QA http://127.0.0.1:${this.address().port}`);
});
