// U-CAD-08 (Codex R2-01): builds the whole app with the page script of
// probe.ts, for the Rust test src-tauri/src/state/cad_e2e/gui.rs, which
// serves it to a headless browser. Same plugins as the app's build.
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";
import { fileURLToPath } from "node:url";

const path = relative => fileURLToPath(new URL(relative, import.meta.url));

export default defineConfig({
  root: path("."),
  publicDir: path("../../public"),
  plugins: [tailwindcss()],
  logLevel: "warn",
  build: { outDir: path("../../node_modules/.cache/lintra-cad-gui"), emptyOutDir: true, target: "es2022" },
});
