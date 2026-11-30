// T-MIG-P7-06: the accessibility oracle itself, and proof that `npm test`
// runs every render of the suite through it (tests/a11y-setup.mjs).
import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { accessibilityProblems } from "./a11y.mjs";

test("the oracle accepts named controls and valid references", () => {
  for (const html of [
    '<button aria-label="Chiudi"><svg aria-hidden="true"></svg></button>',
    '<button type="button">Salva report…</button>',
    '<label for="x">Nome</label><input type="text" id="x"/>',
    '<label><input type="checkbox"/><span>CSV</span></label>',
    '<h2 id="t">Flusso</h2><select aria-labelledby="t"></select>',
    '<pre tabindex="0" aria-label="Testo della licenza">MIT</pre>',
    '<img src="/a.png" alt=""/><div tabindex="-1"></div>',
    '<a href="#main">Vai al contenuto</a>',
  ]) assert.deepEqual(accessibilityProblems(html), [], html);
});

test("the oracle names each missing name, dangling reference, duplicate id and image without alt", () => {
  const cases = [
    ['<button type="button"><svg aria-hidden="true"></svg></button>', /<button type="button"> has no accessible name/],
    ['<input type="text" id="x"/>', /<input type="text" id="x"> has no accessible name/],
    ['<select></select>', /<select> has no accessible name/],
    ['<div role="button"></div>', /role="button"> has no accessible name/],
    ['<div tabindex="0"></div>', /<div> has no accessible name/],
    ['<button aria-labelledby="t">x</button>', /aria-labelledby "t" has no target/],
    ['<p aria-describedby="nope">a</p>', /aria-describedby "nope" has no target/],
    ['<label for="y">Nome</label>', /label for "y" has no target/],
    ['<p id="a"></p><p id="a"></p>', /duplicate id "a"/],
    ['<img src="/a.png"/>', /<img> without alt/],
  ];
  for (const [html, expected] of cases) {
    const problems = accessibilityProblems(html);
    assert.equal(problems.length, 1, `${html}: ${problems}`);
    assert.match(problems[0], expected);
  }
});

test("npm test audits every render: an unnamed control fails the test that renders it", async () => {
  const { audited } = await import("./a11y-setup.mjs");
  const before = audited.renders;
  assert.match(renderToStaticMarkup(createElement("button", { type: "button" }, "Avvia analisi")), /Avvia analisi/);
  assert.equal(audited.renders, before + 1);
  assert.throws(() => renderToStaticMarkup(createElement("button", { type: "button" })), /accessibility: <button type="button"> has no accessible name/);
});
