// T-MIG-P5-01: shell model, semantic markup of the real component and theme
// contrast. The component is compiled by tests/tsx.mjs and rendered with
// react-dom/server.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { loadComponent } from "./tsx.mjs";
import { INITIAL_THEME, INITIAL_VIEW, THEMES, VIEWS, applyTheme, isThemePreference, isViewId } from "../src/shell.ts";

const base = new URL("../", import.meta.url);

test("the bar keeps the ratified sections and starts on Analisi with the system theme", () => {
  assert.deepEqual(VIEWS.map(view => view.label), ["Analisi", "Risultati", "Storico", "Informazioni"]);
  assert.equal(INITIAL_VIEW, "analisi");
  assert.deepEqual(THEMES.map(theme => theme.id), ["system", "light", "dark"]);
  assert.equal(INITIAL_THEME, "system");
});

test("untrusted section and theme values are rejected", () => {
  for (const value of ["", "Analisi", "risultati ", "__proto__", "toString", "report"]) {
    assert.equal(isViewId(value), false, value);
  }
  for (const value of ["", "System", "auto", "constructor", "dark "]) {
    assert.equal(isThemePreference(value), false, value);
  }
  assert.ok(VIEWS.every(view => isViewId(view.id)));
  assert.ok(THEMES.every(theme => isThemePreference(theme.id)));
});

test("an explicit theme sets data-theme and the system theme removes it", () => {
  const root = { dataset: {} };
  applyTheme(root, "dark");
  assert.equal(root.dataset.theme, "dark");
  applyTheme(root, "light");
  assert.equal(root.dataset.theme, "light");
  applyTheme(root, "system");
  assert.equal("theme" in root.dataset, false);
  applyTheme(root, "system");
  assert.equal("theme" in root.dataset, false);
});

const { AppShell, AccountNotice } = await loadComponent("AppShell");

// U-OPS-03: an unusable per-account data root is announced, with no path.
test("an unusable account folder is an alert saying what Lintra will not do", () => {
  assert.equal(renderToStaticMarkup(createElement(AccountNotice, { state: "ready" })), "");
  for (const state of ["unsafe", "filesystem", "unavailable"]) {
    const html = renderToStaticMarkup(createElement(AccountNotice, { state }));
    assert.match(html, /^<p class="notice-warn" role="alert">/);
    assert.match(html, /<svg[^>]*aria-hidden="true"/);
    assert.match(html, /Cartella dati dell’account non utilizzabile\./);
    assert.match(html, /non avvia analisi, diff delle revisioni, nuovi archivi né backup/);
    assert.doesNotMatch(html, /LOCALAPPDATA|\.local\/share/);
  }
  assert.match(renderToStaticMarkup(createElement(AccountNotice, { state: "unsafe" })), /Lintra non la modifica/);
});
const noop = () => {};
function render(props) {
  return renderToStaticMarkup(createElement(AppShell, {
    view: "analisi", onView: noop, theme: "system", onTheme: noop,
    service: { kind: "starting" }, reportAvailable: false, ...props,
  }));
}
const count = (html, pattern) => (html.match(pattern) ?? []).length;

/** Labels of the navigation, one per item, in the order of the markup; null
 * when the list holds anything but items of one button each (T-UR-140). */
function navigation(html) {
  const list = html.match(/<nav aria-label="Sezioni"><ul>([\s\S]*?)<\/ul><\/nav>/)?.[1];
  const items = list?.split(/(?=<li>)/) ?? [];
  const labels = items.map(item => /^<li><button type="button"[^>]*>(?:(?!<\/?(?:li|button)\b)[\s\S])*<\/button><\/li>$/.test(item)
    ? item.match(/<span class="nav-text"><span>([^<]*)<\/span>/)?.[1] : undefined);
  return labels.every(label => label !== undefined) ? labels : null;
}
const SECTIONS = ["Analisi", "Risultati", "Storico", "Informazioni"];

test("the navigation check tells a missing, repeated or moved section", () => {
  const html = render({});
  const items = html.match(/<li><button[\s\S]*?<\/li>/g);
  assert.equal(items.length, 4);
  const page = list => html.replace(items.join(""), list.join(""));
  const [first, second, third, fourth] = items;
  assert.deepEqual(navigation(page(items)), SECTIONS);
  for (const wrong of [[first, second, fourth], [first, second, third, third, fourth], [first, third, second, fourth],
    [first, second, third + "<li></li>", fourth], []]) assert.notDeepEqual(navigation(page(wrong)), SECTIONS);
});

test("landmarks: skip link, banner with labelled navigation, main with one heading", () => {
  // React 19 server rendering hoists image preloads before the root.
  const html = render({}).replace(/^(<link rel="preload" as="image" href="\/brand\/[a-z-]+\.png"\/>)+/, "");
  assert.ok(html.startsWith('<div class="shell"><a class="skip-link" href="#content">Vai al contenuto</a><header class="bar">'));
  assert.deepEqual(navigation(html), SECTIONS);
  assert.match(html, /<main id="content" tabindex="-1"><div class="page-head"><div><p class="crumbs">Lintra \/ Analisi<\/p><h1 tabindex="-1">Analisi<\/h1>/);
  assert.equal(count(html, /<h1\b/g), 1);
  assert.equal(count(html, /<header\b/g), 1);
  assert.equal(count(html, /<main\b/g), 1);
  // CSP: no inline style attributes; images only the two local official
  // logo compositions (img-src 'self'), each with a text alternative.
  assert.equal(count(html, /\sstyle=/g), 0);
  const images = [...html.matchAll(/<img\b[^>]*>/g)].map(match => match[0]);
  assert.equal(images.length, 2);
  for (const image of images) assert.match(image, /src="\/brand\/lintra-logo-(light|dark)\.png" alt="Lintra"/);
  // Icons are decorative: every svg is hidden from assistive technology.
  assert.equal(count(html, /<svg\b/g), count(html, /<svg\b[^>]*aria-hidden="true"/g));
  // Clickable things are buttons or links, never generic elements.
  assert.equal(count(html, /onclick|role="button"/gi), 0);
});

test("exactly the selected section is marked current and titles the main region", () => {
  for (const view of VIEWS) {
    const html = render({ view: view.id });
    assert.equal(count(html, /aria-current="page"/g), 1, view.id);
    assert.match(html, new RegExp(`<button type="button" aria-current="page"><svg[^>]*aria-hidden="true">.*?</svg><span class="nav-text"><span>${view.label}</span>`));
    assert.match(html, new RegExp(`<h1 tabindex="-1">${view.label}</h1>`));
  }
});

test("the theme is a labelled radio group with the preference checked", () => {
  for (const theme of THEMES) {
    const html = render({ theme: theme.id });
    assert.match(html, /<fieldset class="theme"><legend class="bar-label">Tema<\/legend>/);
    assert.equal(count(html, /<input type="radio" name="theme"/g), 3);
    assert.equal(count(html, /checked=""/g), 1);
    assert.match(html, new RegExp(`<label><input type="radio" name="theme" checked="" value="${theme.id}"/><span>${theme.label}</span></label>`));
  }
});

test("service and report states show only what the backend reported", () => {
  assert.match(render({}), /<div class="service"><p role="status">Avvio del servizio…<\/p><\/div>/);
  const ready = render({ service: { kind: "ready", version: "0.1.1-rc.3" }, view: "informazioni" });
  assert.match(ready, /role="status" class="service-ready">Servizio locale pronto</);
  assert.match(ready, /<p class="service-version">v0\.1\.1-rc\.3 · ambiente locale<\/p>/);
  assert.match(ready, /<dt>Versione<\/dt><dd>0\.1\.1-rc\.3<\/dd>/);
  assert.match(render({ view: "informazioni" }), /<dd>Non ancora disponibile<\/dd>/);
  const failed = render({ service: { kind: "error", message: "Servizio non disponibile <x>" } });
  assert.match(failed, /<p class="service" role="alert">Servizio non disponibile &lt;x&gt;<\/p>/);
  assert.equal(count(failed, /role="status"/g), 0);
  assert.match(render({}), /<span class="nav-note">Nessun report<\/span>/);
  assert.match(render({ view: "risultati" }), /Nessun report disponibile\./);
  assert.match(render({ reportAvailable: true }), /<span class="nav-note">Report disponibile<\/span>/);
  // No invented success or KPI on the empty Analisi view.
  const empty = render({});
  assert.match(empty, /Prepara una nuova analisi\./);
  // The selected flow is only what Rust accepted; none means none.
  assert.match(empty, /<p class="flow-chip">Nessuno<\/p>/);
  assert.match(render({ activeFlow: "SYNTHETIC · v1" }), /<p class="flow-chip">SYNTHETIC · v1<\/p>/);
  assert.doesNotMatch(empty, /conform|nessuna violazione|%/i);
});

// WCAG 2 relative luminance contrast on the solid token colours.
function luminance(hex) {
  const [r, g, b] = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map(c => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
function contrast(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}
function palette(scheme) {
  const tokens = readFileSync(new URL("src/tokens.css", base), "utf8");
  const raw = Object.fromEntries([...tokens.matchAll(/--([\w-]+):\s*([^;]+);/g)].map(m => [m[1], m[2].trim()]));
  const resolve = value => {
    const pair = value.match(/^light-dark\((.+),\s*(.+)\)$/);
    if (pair) return resolve(pair[scheme === "light" ? 1 : 2].trim());
    const reference = value.match(/^var\(--([\w-]+)\)$/);
    if (reference) return resolve(raw[reference[1]]);
    assert.match(value, /^#[0-9a-f]{6}$/);
    return value;
  };
  return name => resolve(raw[name]);
}

// Text on background pairs the interface paints (T-MIG-P7-06 adds those of
// P6: sidebar, subtle panels, selected rows, alerts, badges, notes, buttons).
const TEXT_PAIRS = [["ink", "bg"], ["ink", "surface"], ["muted", "bg"], ["muted", "surface"],
  ["accent", "surface"], ["selected-ink", "selected-bg"], ["error", "surface"],
  ["warn", "surface"], ["surface", "accent"], ["on-accent", "accent"],
  ["ink", "sidebar"], ["muted", "sidebar"], ["ink", "subtle"], ["muted", "subtle"], ["error", "subtle"],
  ["accent", "bg"], ["accent", "subtle"], ["selected-ink", "subtle"], ["ink", "selected-bg"], ["muted", "selected-bg"],
  ["ink", "error-bg"], ["error", "error-bg"], ["ink", "warn-bg"], ["warn", "warn-bg"],
  ["success", "surface"], ["success", "success-bg"]];
// Backgrounds that carry no text: marks whose meaning is also written
// (progress bar, selection bar, chart series, status dot) or borders.
const GRAPHIC = new Set(["accent-bar", "border", "success", "chart-1", "chart-2", "chart-3", "chart-4", "chart-5", "chart-6", "chart-8"]);

test("text roles keep at least 4.5:1 and the focus ring 3:1 in both themes", () => {
  for (const scheme of ["light", "dark"]) {
    const color = palette(scheme);
    for (const [fg, bg] of TEXT_PAIRS) {
      const ratio = contrast(color(fg), color(bg));
      assert.ok(ratio >= 4.5, `${scheme} ${fg}/${bg} ${ratio.toFixed(2)}`);
    }
    for (const bg of ["bg", "surface", "selected-bg", "sidebar", "subtle", "error-bg", "warn-bg"]) {
      const ratio = contrast(color("accent"), color(bg));
      assert.ok(ratio >= 3, `${scheme} focus/${bg} ${ratio.toFixed(2)}`);
    }
  }
});

/** Colour problems of the stylesheet and of the components' string literals:
 * - a text or background token with no pair in TEXT_PAIRS (census);
 * - a text and a background token declared together (same CSS rule, same
 *   string literal such as a className) that is not a pair of TEXT_PAIRS.
 * A pair that arises only through inheritance (text of a child on the
 * background of an ancestor) is not visible here: TEXT_PAIRS lists those. */
function colourProblems(css, sources) {
  const rules = css.slice(css.indexOf("}", css.indexOf("@theme")));
  const theme = Object.fromEntries([...css.matchAll(/--color-([\w-]+):\s*var\(--([\w-]+)\)/g)].map(m => [m[1], m[2]]));
  const units = [];
  for (const [, body] of rules.matchAll(/\{([^{}]*)\}/g)) {
    units.push({ where: `rule {${body.trim().slice(0, 60)}}`,
      text: [...body.matchAll(/(?<![\w-])color:\s*var\(--([\w-]+)\)/g)].map(m => m[1]),
      background: [...body.matchAll(/(?<![\w-])background(?:-color)?:[^;]*;/g)]
        .flatMap(m => [...m[0].matchAll(/var\(--([\w-]+)\)/g)].map(token => token[1])) });
  }
  for (const source of sources) {
    for (const [literal] of source.matchAll(/"[^"\n]*"|`[^`\n]*`/g)) {
      const tokens = kind => [...literal.matchAll(new RegExp(`\\b${kind}-([\\w-]+)`, "g"))].map(m => theme[m[1]]).filter(Boolean);
      units.push({ where: literal, text: tokens("text"), background: tokens("bg") });
    }
  }
  const pairs = new Set(TEXT_PAIRS.map(pair => pair.join("/")));
  const checked = { text: new Set(TEXT_PAIRS.map(([fg]) => fg)), background: new Set(TEXT_PAIRS.map(([, bg]) => bg)) };
  const problems = new Set();
  for (const { where, text, background } of units) {
    for (const fg of text) if (!checked.text.has(fg)) problems.add(`text colour ${fg} without a contrast check`);
    for (const bg of background) {
      if (GRAPHIC.has(bg)) continue;
      if (!checked.background.has(bg)) problems.add(`background ${bg} without a contrast check`);
      for (const fg of text) if (!pairs.has(`${fg}/${bg}`)) problems.add(`${fg} on ${bg} without a contrast check: ${where}`);
    }
  }
  const used = kind => new Set(units.flatMap(unit => unit[kind]));
  assert.ok(used("text").size >= 8 && used("background").size >= 10, "the scan found the colours");
  return [...problems];
}
const COMPONENTS = ["AppShell", "AnalysisForm", "RunPanel", "Results", "Charts", "Export", "About", "ui"]
  .map(file => readFileSync(new URL(`src/${file}.tsx`, base), "utf8"));

test("every text and background colour the interface uses is a checked pair", () => {
  const css = readFileSync(new URL("src/style.css", base), "utf8");
  assert.deepEqual(colourProblems(css, COMPONENTS), []);
});

test("a new pairing of known colours is caught (review R2)", () => {
  const css = readFileSync(new URL("src/style.css", base), "utf8");
  // muted and accent are both checked tokens, in other pairs: dark 1.12:1.
  assert.deepEqual(colourProblems(`${css}\n.probe { color: var(--muted); background: var(--accent); }`, COMPONENTS),
    ["muted on accent without a contrast check: rule {color: var(--muted); background: var(--accent);}"]);
  assert.deepEqual(colourProblems(css, [...COMPONENTS, `<p className="text-muted bg-accent">x</p>`]),
    ["muted on accent without a contrast check: \"text-muted bg-accent\""]);
});

test("colours live only in tokens.css", () => {
  for (const file of ["src/style.css", "src/AppShell.tsx", "src/main.tsx"]) {
    const text = readFileSync(new URL(file, base), "utf8");
    assert.doesNotMatch(text, /#[0-9a-f]{3,8}\b|rgb\(|hsl\(/i, file);
  }
});

test("the indeterminate run bar is drawn by the app and stops for reduced motion", () => {
  // The Tailwind preflight border makes WebKitGTK paint <progress> as a still grey block.
  const css = readFileSync(new URL("src/style.css", base), "utf8");
  const bar = css.match(/\.run progress \{([^}]*)\}/)[1];
  assert.match(bar, /appearance: none;/);
  assert.match(bar, /animation: run-bar /);
  assert.match(css, /@keyframes run-bar \{ to \{ background-position: 100% 0, 0 0; \} \}/);
  assert.match(css, /@media \(prefers-reduced-motion: reduce\) \{\s*\.run progress \{ animation: none;/);
});

// T-UR-133: `aria-disabled` never dims the text with opacity: it uses a solid
// pair, so what is painted is the pair measured here.
test("unavailable buttons keep 4.5:1 in both themes and stay recognisable", async () => {
  const { Button } = await loadComponent("ui");
  for (const variant of ["primary", "secondary", "ghost"]) {
    const [, classes] = renderToStaticMarkup(createElement(Button, { variant, "aria-disabled": true }, "Avvia run storica")).match(/class="([^"]*)"/);
    assert.doesNotMatch(classes, /opacity/, variant);
    assert.match(classes, /aria-disabled:text-muted/);
    assert.match(classes, /aria-disabled:cursor-not-allowed/);
    assert.match(classes, /focus-visible:outline-accent/);
    // Over what it is painted on: its own fill, else the page and the cards.
    const fill = variant === "primary" ? ["subtle"] : variant === "secondary" ? ["surface", "subtle"] : ["surface", "bg", "subtle"];
    if (variant === "primary") assert.match(classes, /aria-disabled:bg-subtle aria-disabled:hover:bg-subtle|aria-disabled:bg-subtle.*aria-disabled:hover:bg-subtle/);
    for (const scheme of ["light", "dark"]) {
      const color = palette(scheme);
      for (const bg of fill) assert.ok(contrast(color("muted"), color(bg)) >= 4.5, `${scheme} ${variant} muted/${bg}`);
      assert.notEqual(color("subtle"), color("accent"), "not the colour of an available action");
    }
  }
  // Every primary button of the interface goes through Button or .primary.
  const css = readFileSync(new URL("src/style.css", base), "utf8");
  assert.doesNotMatch(css, /aria-disabled[^{]*\{[^}]*opacity/);
});
