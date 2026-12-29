// T-UR-214…219: the versioned Hallmark skill (.agents/skills/hallmark). Its
// render tier needs a browser that CI does not install, so a stand-in
// Puppeteer, found through the tool's own HALLMARK_PUPPETEER, plays the pages.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { pixelBehind } from "../../../.agents/skills/hallmark/scripts/sloplint-render.mjs";

const SKILL = fileURLToPath(new URL("../../../.agents/skills/hallmark/", import.meta.url));

/** A page's inventory comes from PLAN.links[url]; a screenshot file holds the
 * page's address and PLAN.run, so a test can tell whose picture it is. */
const PUPPETEER = `
const plan = JSON.parse(process.env.PLAN || "{}");
const page = () => ({
  on() {}, async emulateMediaFeatures() {}, async setViewport() {}, async close() {}, async bringToFront() {},
  keyboard: { async press() {} },
  async goto(url) {
    this.url = url;
    if ((plan.unreachable || []).some(x => url.endsWith(x))) throw new Error("net::ERR_CONNECTION_REFUSED");
    return { ok: () => true, status: () => 200 };
  },
  async screenshot({ path }) {
    if ((plan.unshot || []).some(x => path.includes(x))) throw new Error("disk full");
    (await import("node:fs")).writeFileSync(path, this.url + " " + plan.run);
  },
  async evaluate(fn) {
    const none = { fields: [], actions: [], forms: [], headings: [], figures: [], images: [], hooked: [], words: 0 };
    if (fn.name === "inventory") return { ...none, links: (plan.links || {})[this.url] || [] };
    if (fn.name === "focusRing") return null;
    if (/^(lineBreaks|observe)/.test(fn.name)) return [];
    if (String(fn).startsWith("(full)")) return [1440, 900];
    return { words: 0, off: 0 };
  },
});
export default { launch: async () => ({ newPage: async () => page(), close: async () => {} }) };
`;

/** Run `body` in a throwaway project that holds the stand-in browser. */
function project(body) {
  const root = mkdtempSync(join(tmpdir(), "lintra-hallmark-"));
  try {
    const module = join(root, "node_modules", "puppeteer-core");
    mkdirSync(module, { recursive: true });
    writeFileSync(join(module, "package.json"), '{"name":"puppeteer-core","type":"module","main":"index.js"}');
    writeFileSync(join(module, "index.js"), PUPPETEER);
    const node = (script, args, plan = {}) => spawnSync(process.execPath, [join(SKILL, "scripts", script), ...args], {
      cwd: root, encoding: "utf8",
      env: { ...process.env, HALLMARK_PUPPETEER: root, CHROME_PATH: process.execPath, PLAN: JSON.stringify(plan) },
    });
    const lint = (args, plan) => {
      const run = node("sloplint.mjs", [...args, "--json"], plan);
      assert.ok(run.stdout.startsWith("{"), run.stderr);
      return JSON.parse(run.stdout);
    };
    return body({ root, node, lint });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
const lost = report => report.findings.filter(x => x.gate === "kept" && x.grade === "FAIL" && x.evidence.startsWith("links"));
const html = body => `<!doctype html><html lang="en"><head><title>t</title></head><body>${body}</body></html>`;

test("a link lost on one page is not covered by the same link on another", () => project(({ root, lint }) => {
  const write = (name, body) => writeFileSync(join(root, name), html(body));
  const link = '<a href="rooms.html">Rooms</a>';
  write("a.html", link);
  write("b.html", link);
  lint([".", "--before"]);
  assert.deepEqual(lost(lint([".", "--kept"])), []);
  assert.match(lint([".", "--kept"]).summary.kept, /links 2\/2/);

  write("b.html", "<p>Nothing</p>");
  const report = lint([".", "--kept"]);
  assert.deepEqual(lost(report).map(x => x.file), ["b.html"]);
  assert.match(lost(report)[0].evidence, /rooms\.html/);
  assert.match(report.summary.kept, /links 1\/2/);

  write("b.html", "<style>/* Hallmark · dropped rooms.html · the rooms moved to the booking page */</style>");
  const recorded = lint([".", "--kept"]);
  assert.deepEqual(lost(recorded), []);
  assert.match(recorded.summary.kept, /links 1\/2 \(1 dropped on record\)/);

  write("a.html", "<p>Nothing</p>");
  write("b.html", link);
  assert.deepEqual(lost(lint(["a.html", "--kept"])).map(x => x.file), ["a.html"]);
}));

test("a route's lost link is not covered by another route or by the source they share", () => project(({ root, lint }) => {
  writeFileSync(join(root, "Nav.tsx"), 'export const Nav = () => <a href="/pricing">Pricing</a>;');
  const [one, two] = ["http://localhost:3000/", "http://localhost:3000/about"];
  const run = (flag, links) => lint([".", "--render", flag, "--url", one, "--url", two], { links });
  run("--before", { [one]: ["/pricing"], [two]: ["/pricing"] });
  assert.deepEqual(lost(run("--kept", { [one]: ["/pricing"], [two]: ["/pricing"] })), []);
  assert.deepEqual(lost(run("--kept", { [one]: ["/pricing"], [two]: [] })).map(x => x.file), [two]);
  // Behind a closed menu on every route: the source still has it.
  assert.deepEqual(lost(run("--kept", { [one]: [], [two]: [] })), []);
}));

test("two routes with the same readable name keep their own pictures", () => project(({ root, node, lint }) => {
  const urls = ["http://localhost:3000/user/settings", "http://localhost:3000/user-settings"];
  const targets = urls.flatMap(url => ["--url", url]);
  lint(["--render", "--before", ...targets], { run: "first" });
  lint(["--render", "--kept", ...targets], { run: "second" });
  const compare = readFileSync(join(root, ".hallmark", "compare.html"), "utf8");
  const sections = compare.split("<section>").slice(1);
  assert.equal(sections.length, 2);
  sections.forEach((section, i) => {
    assert.ok(section.startsWith(`<h2>${urls[i]}</h2>`));
    const pictures = [...section.matchAll(/src="([^"]+)"/g)].map(x => readFileSync(join(root, ".hallmark", x[1]), "utf8"));
    assert.deepEqual(new Set(pictures), new Set([`${urls[i]} first`, `${urls[i]} second`]));
    assert.equal(pictures.length, 6);
  });

  const shots = routes => {
    const run = node("capture.mjs", ["http://localhost:3000", "--routes", routes, "--sizes", "desktop,phone", "--wait", "0"], { run: "x" });
    assert.equal(run.status, 0, run.stderr);
    return readdirSync(join(root, "images", "screens")).length;
  };
  assert.equal(shots("/user/settings,/user-settings,/,/home"), 8);
  assert.ok(readdirSync(join(root, "images", "screens")).includes("screen-user-settings-desktop.png"));
}));

test("a comparison never shows an earlier attempt's pictures", () => project(({ root, lint }) => {
  const url = "http://localhost:3000/";
  const go = (flag, plan) => lint(["--render", flag, "--url", url], plan);
  const compare = () => readdirSync(join(root, ".hallmark")).includes("compare.html")
    ? [...readFileSync(join(root, ".hallmark", "compare.html"), "utf8").matchAll(/src="(shots[^"]+)"/g)].map(x => readFileSync(join(root, ".hallmark", x[1]), "utf8"))
    : null;
  const render = report => report.findings.filter(x => x.gate === "render").map(x => `${x.grade} ${x.evidence}`);
  go("--before", { run: "before" });
  go("--kept", { run: "one" });
  assert.deepEqual(compare(), Array(3).fill(`${url} one`));
  assert.deepEqual(render(go("--kept", { run: "two" })), []);
  assert.deepEqual(compare(), Array(3).fill(`${url} two`));

  const partial = render(go("--kept", { run: "three", unshot: ["-375.png"] }));
  assert.equal(partial.length, 1);
  assert.match(partial[0], /^WARN screenshots not taken: 375 \(disk full\)/);
  assert.deepEqual(compare(), Array(2).fill(`${url} three`));

  assert.match(render(go("--kept", { run: "four", unreachable: ["3000/"] })).join(), /^FAIL the page did not render/);
  assert.equal(compare(), null);
}));

/** An inline style as the CSSOM keeps it: values, priorities, cssText. */
class Style {
  #set = new Map();
  constructor(css) { this.cssText = css; }
  get cssText() { return [...this.#set].map(([k, [v, p]]) => `${k}: ${v}${p ? " !important" : ""};`).join(" "); }
  set cssText(css) {
    this.#set = new Map(css.split(";").filter(x => x.trim()).map(x => {
      const [, k, v, p] = /^\s*([\w-]+):\s*(.*?)\s*(!important)?$/.exec(x);
      return [k, [v, p ? "important" : ""]];
    }));
  }
  setProperty(k, v, p = "") { this.#set.set(k, [v, p]); }
  removeProperty(k) { this.#set.delete(k); }
}

test("measuring the contrast gives the inline style back, also when it fails", async () => {
  const cases = ["color: rgb(200, 200, 200);", "color: red !important; text-shadow: 0 0 2px black;", "margin: 0px;", null];
  const names = ["document", "window", "innerWidth", "innerHeight", "scrollX", "scrollY", "requestAnimationFrame"];
  const saved = names.map(name => Object.getOwnPropertyDescriptor(globalThis, name));
  try {
    for (const css of cases) for (const broken of [false, true]) {
      const attributes = new Map([["data-hm-probe", "1"], ...(css == null ? [] : [["style", css]])]);
      const element = {
        style: new Style(css || ""), scrollIntoView() {},
        hasAttribute: name => attributes.has(name), removeAttribute: name => attributes.delete(name),
        getBoundingClientRect: () => ({ left: 0, top: 0, right: 50, bottom: 20 }),
      };
      const values = [{ querySelector: () => (attributes.has("data-hm-probe") ? element : null) }, { scrollTo() {} }, 1280, 800, 0, 0, f => setTimeout(f, 0)];
      names.forEach((name, i) => Object.defineProperty(globalThis, name, { value: values[i], configurable: true, writable: true }));
      let during;
      await pixelBehind({
        evaluate: async (fn, ...args) => fn(...args),
        screenshot: async () => { during = element.style.cssText; if (broken) throw new Error("no picture"); return ""; },
      }, 1);
      assert.match(during, /(^|; )color: transparent !important/);
      assert.equal(element.style.cssText, css || "");
      assert.deepEqual([...attributes.keys()], css == null ? [] : ["style"]);
    }
  } finally {
    names.forEach((name, i) => (saved[i] ? Object.defineProperty(globalThis, name, saved[i]) : delete globalThis[name]));
  }
});

test("gate 76 reads the credit in HTML and in component markup", () => project(({ root, lint }) => {
  const { photos } = JSON.parse(readFileSync(join(SKILL, "scripts", "photos.json"), "utf8"));
  const photo = photos.find(x => x.license.startsWith("CC BY"));
  const free = photos.find(x => x.license === "CC0" || x.license.startsWith("Public domain"));
  const image = x => `<img src="${x.file}" alt="a" width="10" height="10">`;
  const credit = `<a href="${photo.page}">${photo.author}</a> (${photo.license}, Wikimedia Commons)`;
  const uncredited = (name, text) => {
    writeFileSync(join(root, name), text);
    try { return lint([name]).findings.filter(x => x.gate === "76" && /no credit/.test(x.evidence)).length; }
    finally { rmSync(join(root, name)); }
  };
  const vue = body => `<template><main>${body}</main></template>\n<script setup>\nconst x = 1;\n</script>\n`;
  const jsx = body => `export const Page = () => <main>${body.replace(/<img([^>]*)>/g, "<img$1 />")}</main>;`;
  for (const [name, wrap] of [["p.html", html], ["P.vue", vue], ["P.tsx", jsx]]) {
    assert.equal(uncredited(name, wrap(`${image(photo)}<footer data-credits>Photographs: ${credit}</footer>`)), 0, name);
    assert.equal(uncredited(name, wrap(image(photo))), 1, name);
    assert.equal(uncredited(name, wrap(`${image(photo)}<footer data-credits>Photographs: ${photo.license}</footer>`)), 1, name);
    assert.equal(uncredited(name, wrap(image(free))), 0, name);
  }
  assert.equal(uncredited("P.vue", vue(`${image(photo)}<!-- <p data-credits>${credit}</p> -->`)), 1);
}));

test("the theme parsers read LF and CRLF alike", () => project(({ root }) => {
  const copy = join(root, "hallmark");
  cpSync(SKILL, copy, { recursive: true });
  for (const entry of readdirSync(copy, { recursive: true, withFileTypes: true })) {
    if (!entry.isFile() || !/\.(md|mjs|json|yaml|css|html|vue|tsx)$/.test(entry.name)) continue;
    const file = join(entry.parentPath, entry.name);
    writeFileSync(file, readFileSync(file, "utf8").replace(/\r?\n/g, "\r\n"));
  }
  const run = (script, ...args) => spawnSync(process.execPath, [join(copy, "scripts", script), ...args], { cwd: root, encoding: "utf8" });
  const themes = join(copy, "references", "themes");
  const names = readdirSync(themes).filter(x => x.endsWith(".md") && x !== "README.md");
  const index = run("theme.mjs", "index");
  assert.equal(index.status, 0, index.stderr);
  assert.match(index.stdout, new RegExp(`indexed ${names.length} themes`));
  const indexed = folder => JSON.parse(readFileSync(join(folder, "references", "themes", "index.json"), "utf8")).themes;
  assert.deepEqual(indexed(copy), indexed(SKILL));
  const check = run("refcheck.mjs", "--errors");
  assert.equal(check.status, 0, check.stdout);

  const theme = join(themes, names[0]);
  assert.equal(run("theme.mjs", "validate", theme).status, 0);
  writeFileSync(theme, readFileSync(theme, "utf8").replace(/^genre:.*\r\n/m, ""));
  const missing = run("theme.mjs", "validate", theme);
  assert.equal(missing.status, 1);
  assert.match(missing.stdout, /header is missing "genre"/);
}));
