// Run after `bun run build` with `bun examples/node.mts`, or with Node 22.18 or later, which strips the types.
import { createRequire } from "node:module";
import type * as Markers from "../index.js";

const { convert, convertAsync } = createRequire(import.meta.url)("../index.js") as typeof Markers;

const html = `
  <nav>Home | Blog</nav>
  <h1>Release notes</h1>
  <p>Read the <a href="/docs/intro">intro</a>.</p>
  <ul><li>Tables</li><li>Task lists</li></ul>
  <p class="ad">Buy now!</p>
`;

console.log(convert(html));
console.log("---");

console.log(
  convert(html, {
    headingStyle: "setext",
    bulletMarker: "*",
    linkStyle: "referenced",
    baseUrl: "https://example.com",
    excludeSelectors: ["nav", ".ad"],
  }),
);
console.log("---");

console.log(await convertAsync("<h2>Async</h2>"));
