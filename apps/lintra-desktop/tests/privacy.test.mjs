// T-MIG-P7-03: privacy of the renderer (ADR-MIG-003, "PHI in log/cache/DOM
// persistente"). Report values may be personal data: the renderer must not
// write them anywhere that outlives the page or leaves the process, so no
// web storage, cookie, Cache API, service or shared worker, broadcast,
// history state or console call exists in the sources. The page itself keeps
// only the current window (bounded page cache, tests/grid.test.mjs).
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const SINKS = [
  /\blocalStorage\b/, /\bsessionStorage\b/, /\bindexedDB\b/, /\bdocument\.cookie\b/, /\bcookieStore\b/,
  /\bcaches\b/, /\bserviceWorker\b/, /\bnavigator\.storage\b/, /\bSharedWorker\b/, /\bnew Worker\b/,
  /\bBroadcastChannel\b/, /\bhistory\.(pushState|replaceState)\b/, /\bwindow\.name\b/, /\bconsole\./,
  /\bnavigator\.clipboard\b/, /\bdocument\.execCommand\b/,
];

const DIRECTORY = new URL("../src/", import.meta.url);
const SOURCES = readdirSync(DIRECTORY).filter(file => /\.(ts|tsx)$/.test(file));

test("the renderer sources have no persistent, shared or logging sink for data", () => {
  assert.ok(SOURCES.length >= 10, "every source file is audited");
  for (const name of SOURCES) {
    // Comments may name what is forbidden; code may not use it.
    const code = readFileSync(new URL(name, DIRECTORY), "utf8").replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/.*$/gm, "");
    for (const sink of SINKS) assert.doesNotMatch(code, sink, `${name}: ${sink}`);
  }
});

test("the audit sees a sink when one is written", () => {
  // Guards the patterns themselves: each must catch its own minimal use.
  const uses = ["localStorage.setItem(k, v)", "sessionStorage.x", "indexedDB.open(n)", "document.cookie = v", "cookieStore.set(k)",
    "caches.open(n)", "navigator.serviceWorker.register(u)", "navigator.storage.persist()", "new SharedWorker(u)", "new Worker(u)",
    "new BroadcastChannel(n)", "history.pushState(s, t)", "window.name = v", "console.log(row)",
    "navigator.clipboard.writeText(v)", "document.execCommand('copy')"];
  assert.equal(uses.length, SINKS.length);
  uses.forEach((use, index) => assert.match(use, SINKS[index], use));
});
