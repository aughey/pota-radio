// Separate origin keeps QA browsing independent of the operator's real log.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { resolve, extname } from "node:path";
const root = resolve("dist");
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
  const file =
    path === "/__qa/cw"
      ? resolve("tests/browser-cw.html")
      : resolve(root, "." + (path === "/" ? "/index.html" : path));
  if (
    !file.startsWith(root + "\\") &&
    file !== resolve("tests/browser-cw.html")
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
}).listen(8082, "127.0.0.1", () => console.log("QA http://127.0.0.1:8082"));
