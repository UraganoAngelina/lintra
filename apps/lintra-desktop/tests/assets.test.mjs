import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { test } from "node:test";

const base = new URL("../", import.meta.url);
const repository = new URL("../../", base);
const provenance = JSON.parse(readFileSync(new URL("assets-provenance.json", base), "utf8"));
const sha = bytes => createHash("sha256").update(bytes).digest("hex");

test("local fonts and OFL license retain source bytes and attribution", () => {
  // T-MIG-P9-04: the Slint sources live only in the archive tag; the copies
  // keep the digests the sources had there (checked when the tag was made).
  for (const entry of provenance.fonts) {
    assert.match(entry.archived_source, /^slint-legacy-final:ui\/ui\/fonts\/[^/]+$/);
    assert.equal(sha(readFileSync(new URL(entry.destination, base))), entry.sha256);
  }
  for (const [path, hash] of Object.entries(provenance.token_sources)) {
    assert.equal(sha(readFileSync(new URL(path, repository))), hash, path);
  }
});

test("CSS font resources are local and every declared font is packaged", () => {
  const tokens = readFileSync(new URL("src/tokens.css", base), "utf8");
  assert.doesNotMatch(tokens, /https?:|@import/);
  const fonts = [...tokens.matchAll(/url\("(\/fonts\/[^"/]+)"\)/g)];
  assert.equal(fonts.length, 3);
  for (const [, path] of fonts) assert.ok(readFileSync(new URL(`public${path}`, base)).length > 0);
  assert.match(tokens, /--brand: #0b2a5b;/);
  assert.match(tokens, /--brand-cyan: #00c2e8;/);
});

// T-MIG-P8-02, asset local only: the static files the app ships (public/ and
// the executable icons) are exactly the declared ones, at the declared bytes,
// and the page and bundle configuration name only local files.
const files = dir => readdirSync(new URL(`${dir}/`, base), { recursive: true })
  .map(path => `${dir}/${path.replace(/\\/g, "/")}`)
  .filter(path => statSync(new URL(path, base)).isFile());

test("every shipped static asset is declared with its hash and nothing is fetched remotely", () => {
  const declared = new Map([...provenance.fonts, ...provenance.brand_assets.files, ...provenance.app_icons.files]
    .map(entry => [entry.destination, entry.sha256]));
  // THIRD_PARTY_NOTICES is bound block by block in information.test.mjs.
  const shipped = [...files("public"), ...files("src-tauri/icons")].filter(path => path !== provenance.notices.file);
  assert.deepEqual(shipped.sort(), [...declared.keys()].sort());
  for (const [path, hash] of declared) assert.equal(sha(readFileSync(new URL(path, base))), hash, path);
  // T-MIG-P8-04: product icons from the author's app mark (source outside the
  // repository, bound by hash); the ICO carries every size Windows asks for.
  const ico = readFileSync(new URL("src-tauri/icons/icon.ico", base));
  const sizes = Array.from({ length: ico.readUInt16LE(4) }, (_, i) => ico[6 + 16 * i] || 256);
  assert.deepEqual(sizes, [256, 128, 64, 48, 32, 24, 16]);
  const png = readFileSync(new URL("src-tauri/icons/128x128.png", base));
  assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [128, 128]);
  const config = JSON.parse(readFileSync(new URL("src-tauri/tauri.conf.json", base), "utf8"));
  for (const icon of config.bundle.icon) assert.ok(declared.has(`src-tauri/${icon}`), icon);
  assert.doesNotMatch(readFileSync(new URL("index.html", base), "utf8"), /(?:src|href)="(?:[a-z]+:)?\/\//i);
});
