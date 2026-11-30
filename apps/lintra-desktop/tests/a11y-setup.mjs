// T-MIG-P7-06: loaded by `npm test` (node --import) before the test files.
// Every view the suite renders with react-dom/server goes through the
// accessibility oracle of tests/a11y.mjs; a render that breaks it throws, so
// the test that produced it fails and names the problem. The test files
// import the CommonJS react-dom/server after this module replaced the export.
import { createRequire } from "node:module";
import { accessibilityProblems } from "./a11y.mjs";

const server = createRequire(import.meta.url)("react-dom/server");
const render = server.renderToStaticMarkup;
export const audited = { renders: 0 };
server.renderToStaticMarkup = (...args) => {
  const html = render(...args);
  const problems = accessibilityProblems(html);
  if (problems.length) throw new Error(`accessibility: ${problems.join("; ")}`);
  audited.renders += 1;
  return html;
};
