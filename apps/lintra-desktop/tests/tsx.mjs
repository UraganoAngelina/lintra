// Loads a real src/*.tsx component for server-side rendering in Node tests.
// Compiled with the Oxc transform already shipped by Vite (no new dependency);
// relative imports are rewritten to the source files (Node strips TS types).
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { transformWithOxc } from "vite";

const base = new URL("../", import.meta.url);

// Written under node_modules so bare imports (react) resolve as in the app.
const directory = new URL("node_modules/.cache/lintra-component-test/", base);

/** Compiles src/<name>.tsx and, recursively, the .tsx modules it imports
 * (T-MIG-P6-01: src/ui.tsx); .ts modules are imported as sources. */
async function compile(name, hooks = null) {
  const source = readFileSync(new URL(`src/${name}.tsx`, base), "utf8");
  const { code } = await transformWithOxc(source, `${name}.tsx`, { lang: "tsx", jsx: { runtime: "automatic" } });
  const components = [];
  let rewritten = code.replace(/from "\.\/([A-Za-z]+)";/g, (_, module) => {
    const tsx = new URL(`src/${module}.tsx`, base);
    try { readFileSync(tsx); components.push(module); return `from ${JSON.stringify(new URL(`${module}.mjs`, directory).href)};`; } catch { /* a .ts module */ }
    const file = new URL(`src/${module}.ts`, base);
    assert.doesNotThrow(() => readFileSync(file), `missing src/${module}.ts`);
    return `from ${JSON.stringify(file.href)};`;
  });
  if (hooks !== null) {
    assert.match(rewritten, /from "react";/, `src/${name}.tsx imports no hook from react`);
    rewritten = rewritten.replace(/from "react";/, `from ${JSON.stringify(hooks)};`);
  }
  mkdirSync(directory, { recursive: true });
  for (const module of components) await compile(module);
  const file = new URL(`${name}${hooks === null ? "" : ".hooks"}.mjs`, directory);
  writeFileSync(file, rewritten);
  return file;
}

export async function loadComponent(name) {
  return import((await compile(name)).href);
}

/** As loadComponent, with the module's own `react` import pointed at the
 * `hooks` module (tests/hooks.mjs): a real hook runs without a DOM. */
export async function loadWithHooks(name, hooks) {
  return import((await compile(name, hooks)).href);
}
