// T-MIG-P7-02: XSS and content injection in the renderer. Every string a
// report carries (codes, messages, expectations, values read from the input,
// field and trace names, context, domain values, provenance) comes from Rust
// and may come from a hostile input file or bundle. The renderer must keep
// it text: these tests audit the sources for any HTML, script or network
// sink, and render each component that shows such strings with payloads
// that would execute or load something if they reached the DOM as markup.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { loadComponent } from "./tsx.mjs";
import { INITIAL_SELECTION } from "../src/analysis.ts";

globalThis.window = { crypto: globalThis.crypto };
const { ResultsGrid, DetailPanel, ContextEntries, DomainValues } = await loadComponent("Results");
const { Charts } = await loadComponent("Charts");
const { About } = await loadComponent("About");

const COLLECTOR = "http://127.0.0.1:49183";
// Markup, event handlers, URL schemes, CSS and template payloads.
const PAYLOADS = [
  `<img src="${COLLECTOR}/i" onerror="window.__x=1">`,
  `<script src="${COLLECTOR}/s"></script><script>window.__x=1</script>`,
  `"><svg onload=alert(1)>`,
  `javascript:alert(1)`,
  `<a href="javascript:alert(1)">x</a>`,
  `<iframe src="${COLLECTOR}/f"></iframe><object data="${COLLECTOR}/o"></object>`,
  `<style>@import url(${COLLECTOR}/c)</style><link rel="stylesheet" href="${COLLECTOR}/l">`,
  `' onmouseover='alert(1)`,
  `{{constructor.constructor('alert(1)')()}}`,
  `&lt;img src=x&gt; &amp;#60;`,
];
const preview = (text, complete = true) => ({ schemaVersion: 1, text, complete });

/** The markup holds no element or attribute the payload could have created.
 * Only real tags are examined (escaped text has no "<"): no active or
 * loading element, images only the local logos, no event handler, no URL
 * attribute towards a scheme or host (so nothing reaches the collector). */
function inert(html, payload) {
  for (const [tag, name, attributes] of html.matchAll(/<([a-zA-Z][\w-]*)\b([^>]*)>/g)) {
    assert.ok(!["script", "iframe", "object", "embed", "style", "link", "meta", "base", "form", "a"].includes(name.toLowerCase()), `${payload}: ${tag}`);
    assert.ok(name.toLowerCase() !== "img" || /src="\/brand\/lintra-logo-(light|dark)\.png"/.test(attributes), `${payload}: ${tag}`);
    // Attribute names (values removed: an escaped payload inside an
    // aria-label or a text alternative is text, not markup).
    const names = attributes.replace(/"[^"]*"/g, '""');
    assert.doesNotMatch(names, /\son[a-z]+=/i, `${payload}: ${tag}`);
    for (const [, attribute, value] of attributes.matchAll(/\b(href|src|action|data|formaction|xlink:href|srcset|poster)="([^"]*)"/gi)) {
      assert.ok(value.startsWith("/brand/") || value.startsWith("#"), `${payload}: ${attribute}="${value}"`);
    }
  }
}
/** The payload is shown, escaped, as text. */
function shown(html, payload) {
  const escaped = payload.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&#x27;");
  assert.ok(html.includes(escaped), `${payload} not shown as text`);
}

test("no renderer source has an HTML, eval, URL or network sink", () => {
  const directory = new URL("../src/", import.meta.url);
  for (const name of readdirSync(directory).filter(file => /\.(ts|tsx)$/.test(file))) {
    const source = readFileSync(new URL(name, directory), "utf8");
    for (const sink of [/dangerouslySetInnerHTML/, /\binnerHTML\b/, /\bouterHTML\b/, /insertAdjacentHTML/, /document\.write/,
      /\beval\s*\(/, /new Function\b/, /\bsetTimeout\(\s*["'`]/, /\bsetInterval\(\s*["'`]/, /\bfetch\s*\(/, /XMLHttpRequest/,
      /\bWebSocket\b/, /\bEventSource\b/, /sendBeacon/, /window\.open/, /\bimport\s*\(/, /location\.(href|assign|replace)/,
      /createContextualFragment/, /DOMParser/, /srcdoc/i]) {
      assert.doesNotMatch(source, sink, `${name}: ${sink}`);
    }
    // URL and style attributes only as constants: the skip link and the
    // two local logos. No value from a DTO can become a URL or a style.
    for (const attribute of source.matchAll(/\b(href|src|style|action|formAction|xlinkHref|poster|data)=(\{|"[^"]*")/g)) {
      assert.ok(["href=\"#content\"", "src=\"/brand/lintra-logo-light.png\"", "src=\"/brand/lintra-logo-dark.png\""]
        .includes(attribute[0]), `${name}: ${attribute[0]}`);
    }
  }
});

test("grid rows keep codes, field names, messages and values as text", () => {
  for (const payload of PAYLOADS) {
    const row = { schemaVersion: 1, diagnostic_ref: "d_1", ordinal: "0", line: "1", trace_ref: "trace_0",
      code: preview(payload), field: preview(payload), message: preview(payload, false), expected: preview(payload), actual: preview(payload) };
    const page = { schemaVersion: 1, query_ref: "q_1", run: {}, page_generation: "1", offset: "0", rows: [row], next_offset: "1",
      has_more: false, total_matches: "1", total_diagnostics: "1" };
    const html = renderToStaticMarkup(createElement(ResultsGrid, { page, traces: new Map([["trace_0", preview(payload)]]) }));
    inert(html, payload);
    shown(html, payload);
  }
});

test("the detail panel keeps every component, the trace name and the guide as text", () => {
  for (const payload of PAYLOADS) {
    const part = kind => ({ schemaVersion: 1, component_ref: `x_${kind}`, kind, preview: preview(payload) });
    const detail = { schemaVersion: 1, selection_ref: "s_1", query_ref: "q_1", diagnostic_ref: "d_1", run: {}, line: "1",
      trace_ref: "trace_0", field_position: { schemaVersion: 1, start: "1", end: "3", units: "one_based_inclusive_bytes" },
      actual_visibility: "available", source_count: "1",
      components: ["code", "message", "expected", "field_name", "guide", "actual", "sioc_record_id"].map(part) };
    const html = renderToStaticMarkup(createElement(DetailPanel, {
      state: { status: "ready", selection: { query_ref: "q_1", ordinal: "0", diagnostic_ref: "d_1" }, detail },
      traces: new Map([["trace_0", preview(payload)]]), onRetry() {} }));
    inert(html, payload);
    shown(html, payload);
  }
});

test("context entries and domain values (of any trace) stay text", () => {
  for (const payload of PAYLOADS) {
    const entry = { schemaVersion: 1, trace: preview(payload), field: preview(payload), component_ref: null, value: preview(payload), visibility: "available" };
    let html = renderToStaticMarkup(createElement(ContextEntries, { selectionRef: "s_1",
      page: { schemaVersion: 1, selection_ref: "s_1", offset: "0", entries: [entry], next_offset: "1", has_more: false } }));
    inert(html, payload);
    shown(html, payload);
    const domain = { schemaVersion: 1, kind: "allowed_values", conditional: false, expected_sha256: null, actual_sha256: null, status: "available",
      entries: [{ schemaVersion: 1, component_ref: "x_v", preview: preview(payload) }], next_cursor: null };
    html = renderToStaticMarkup(createElement(DomainValues, { selectionRef: "s_1", domain }));
    inert(html, payload);
    shown(html, payload);
  }
});

test("chart labels and their SVG text alternatives stay text", () => {
  for (const payload of PAYLOADS) {
    const overview = { schemaVersion: 1, run: {}, records_processed: "3", valid_records: "1", invalid_records: "2", total_errors: "2",
      by_code: [{ schemaVersion: 1, code: preview(payload), count: "2" }],
      by_trace: [{ schemaVersion: 1, trace_ref: "trace_0", trace: preview(payload), count: "2" }] };
    const html = renderToStaticMarkup(createElement(Charts, { overview, scope: "complete" }));
    inert(html, payload);
    shown(html, payload);
  }
});

test("report provenance in Informazioni stays text", () => {
  for (const payload of PAYLOADS) {
    const bundle = { schemaVersion: 1, bundle_source: "external", bundle_version: payload, bundle_manifest_status: "present" };
    const about = { schemaVersion: 1, report_ref: "p_1", run: { schemaVersion: 1, instance_id: "a".repeat(32), run_id: "1" },
      app_version: "0.1.1-rc.3", validator_version: preview(payload), flow_id: preview(payload), schema_version: preview(payload),
      schema_hash: preview(payload), mode: "full", status: "completed_invalid", completeness: "complete", truncated: false,
      exportable: true, trace_count: "2", reference_dataset_count: "0", bundle };
    const html = renderToStaticMarkup(createElement(About, { version: "0.1.1-rc.3", selection: INITIAL_SELECTION,
      report: { status: "ready", about }, notices: [] }));
    inert(html, payload);
    shown(html, payload);
  }
});
