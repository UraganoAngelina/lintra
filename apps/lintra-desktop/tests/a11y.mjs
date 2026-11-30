// T-MIG-P7-06: accessibility oracle for the static markup the tests render
// with react-dom/server. It checks what the markup alone can prove (brief:
// «ogni controllo ha label»; references and ids for assistive technology):
// - every interactive element has a non-empty accessible name;
// - for / aria-labelledby / aria-describedby / aria-controls point to ids that
//   exist in the same markup;
// - ids are unique and images have an alt.
// Focus order, contrast and visible states are checked elsewhere (shell tests
// and native keyboard captures). React's markup is well formed, so a small
// tokenizer is enough; it is not a general HTML parser.
const VOID = new Set(["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"]);
const ROLES = new Set(["button", "link", "checkbox", "radio", "switch", "tab", "menuitem", "option", "combobox",
  "textbox", "slider", "spinbutton", "listbox", "grid", "searchbox"]);
const ENTITIES = { amp: "&", lt: "<", gt: ">", quot: "\"", apos: "'", nbsp: " " };

function decode(text) {
  return text.replace(/&(#x[0-9a-f]+|#\d+|\w+);/gi, (whole, code) =>
    code[0] === "#" ? String.fromCodePoint(code[1].toLowerCase() === "x" ? parseInt(code.slice(2), 16) : Number(code.slice(1)))
      : ENTITIES[code] ?? whole);
}

export function parse(html) {
  const root = { tag: "#root", attrs: {}, children: [], parent: null };
  let current = root;
  for (const match of html.matchAll(/<!--[\s\S]*?-->|<(\/?)([a-zA-Z][\w-]*)((?:\s+[^\s=>/]+(?:="[^"]*")?)*)\s*(\/?)>|([^<]+)/g)) {
    const [, closing, name, attributes, selfClosing, text] = match;
    if (text !== undefined) { current.children.push({ text: decode(text) }); continue; }
    if (name === undefined) continue; // comment
    const tag = name.toLowerCase();
    if (closing) {
      let node = current;
      while (node !== root && node.tag !== tag) node = node.parent;
      if (node !== root) current = node.parent;
      continue;
    }
    const attrs = {};
    for (const [, key, value] of attributes.matchAll(/([^\s=>/]+)(?:="([^"]*)")?/g)) attrs[key.toLowerCase()] = value === undefined ? "" : decode(value);
    const node = { tag, attrs, children: [], parent: current };
    current.children.push(node);
    if (!selfClosing && !VOID.has(tag)) current = node;
  }
  return root;
}

function* elements(node) {
  for (const child of node.children ?? []) {
    if (child.tag) { yield child; yield* elements(child); }
  }
}

/** Visible text of a subtree as a name source: text, img alt, aria-label of
 * descendants; aria-hidden subtrees are skipped. */
function text(node) {
  if (node.text !== undefined) return node.text;
  if (node.attrs["aria-hidden"] === "true") return "";
  if (node.tag === "img") return node.attrs.alt ?? "";
  if (node.attrs["aria-label"]) return node.attrs["aria-label"];
  return node.children.map(text).join("");
}

function interactive(node) {
  const { tag, attrs } = node;
  if (tag === "input") return attrs.type !== "hidden";
  if (["button", "select", "textarea", "summary"].includes(tag)) return true;
  if (tag === "a") return "href" in attrs;
  if (ROLES.has(attrs.role)) return true;
  return "tabindex" in attrs && Number(attrs.tabindex) >= 0;
}

/** Problems found in `html`; an empty list means the oracle passes. */
export function accessibilityProblems(html) {
  const root = parse(html);
  const all = [...elements(root)];
  const ids = new Map();
  const problems = [];
  for (const node of all) {
    if (node.attrs.id === undefined) continue;
    if (ids.has(node.attrs.id)) problems.push(`duplicate id "${node.attrs.id}"`);
    ids.set(node.attrs.id, node);
  }
  const describe = node => `<${node.tag}${Object.entries(node.attrs).filter(([k]) => ["id", "class", "type", "role", "name"].includes(k)).map(([k, v]) => ` ${k}="${v}"`).join("")}>`;
  for (const node of all) {
    for (const key of ["aria-labelledby", "aria-describedby", "aria-controls"]) {
      for (const id of (node.attrs[key] ?? "").split(/\s+/).filter(Boolean)) {
        if (!ids.has(id)) problems.push(`${describe(node)} ${key} "${id}" has no target`);
      }
    }
    if (node.tag === "label" && node.attrs.for !== undefined && !ids.has(node.attrs.for)) problems.push(`label for "${node.attrs.for}" has no target`);
    if (node.tag === "img" && node.attrs.alt === undefined) problems.push(`${describe(node)} without alt`);
    if (!interactive(node)) continue;
    const labelledBy = (node.attrs["aria-labelledby"] ?? "").split(/\s+/).filter(Boolean).map(id => ids.get(id)).filter(Boolean);
    let ancestor = node.parent;
    while (ancestor && ancestor.tag !== "label") ancestor = ancestor.parent;
    const labels = all.filter(label => label.tag === "label" && node.attrs.id !== undefined && label.attrs.for === node.attrs.id);
    const ownText = ["input", "select", "textarea"].includes(node.tag) ? "" : text(node);
    const name = [node.attrs["aria-label"] ?? "", ...labelledBy.map(text), ...labels.map(text), ancestor ? text(ancestor) : "",
      ownText, node.attrs.title ?? "", node.tag === "input" && ["button", "submit"].includes(node.attrs.type) ? node.attrs.value ?? "" : ""]
      .join(" ").trim();
    if (!name) problems.push(`${describe(node)} has no accessible name`);
  }
  return problems;
}
