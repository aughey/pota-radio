import { defineConfig } from "vite";

export default defineConfig({
  publicDir: false,
  base: "./",
  worker: { format: "es" },
  build: {
    outDir: "web-dist",
    lib: {
      entry: "web/bridge.ts",
      formats: ["es"],
      fileName: () => "bridge.js",
      cssFileName: "bridge",
    },
    rollupOptions: { output: { assetFileNames: "[name][extname]" } },
  },
});
